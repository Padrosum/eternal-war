"""Cehennem efendileri (padrosum.uk "Cehennem Efendileri"): Lucifer'in safına
geçen büyük melekler. Beşi meleklerin figürünü (angels.figure) kendi günahının
gövdesi, başı ve işaretleriyle kullanır; Beelzebub (sinek başlı obur) ve Satan
(yılan gövdeli ayartıcı) baştan kurulur.

Ayakları orijinde, yüzleri -Y'ye dönük.
"""

import math
import os
import sys

from mathutils import Euler, Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import angels as A  # noqa: E402
import demons as D  # noqa: E402
import sculpt as S  # noqa: E402
from sculpt import TAU, gauss, lerp, smoothstep  # noqa: E402

V = Vector

FALLEN = dict(halo="broken", whites=False, tatter=2, cape_trim=True)


# ---------------------------------------------------------------- Mammon

def x_mammon(f, o, m, face):
    """Altına gömülü obez kral: taç, yüzükler, sikke zincirleri, kese ve sikke yığını."""
    f.add("Head", A.crown(face, m["trim"], m["ruby"], n=8, h=0.13))
    for k in range(2):  # gıdık
        f.add("Jaw" if k == 0 else "Head", S.sweep(f"chinfat{k}", [face.c + V((x, y, -0.150 - 0.034 * k + 0.35 * abs(x))) for x, y in ((-0.095, 0.0), (-0.055, -0.065), (0, -0.085), (0.055, -0.065), (0.095, 0.0))], [0.01, 0.034, 0.040, 0.034, 0.01], m["skin"], seg=8, sub=2))
    for r, (z, y, w) in enumerate(((1.50, -0.215, 0.17), (1.40, -0.285, 0.22), (1.27, -0.345, 0.25))):  # üç sıra sikke zincir
        n = 9 + 2 * r
        for k in range(n):
            u = k / (n - 1) * 2 - 1
            p = V((u * w, y + 0.11 * u * u, z + 0.10 * u * u))
            f.add("Body", S.lathe(f"coin{r}{k}", [(0, 0.009), (0.024, 0.008), (0.029, 0.0), (0.024, -0.004)], p, (u * 0.5, -1, 0.25), m["trim"], seg=9))
    f.add("Body", S.orb("bigruby", (0, -0.365, 1.215), (0.034, 0.018, 0.042), m["ruby"], 7, 5))
    h = V(o["hand_l"])  # kese
    f.arm(-1, S.sweep("sack", [h + V((0, 0, 0.05)), h, h + V((0, -0.01, -0.07)), h + V((0, -0.02, -0.17)), h + V((0, -0.02, -0.28))], [0.055, 0.026, 0.085, 0.130, 0.05], m["leather"], seg=11, sub=3), S.ring("sackrope", h + V((0, 0, -0.01)), 0.030, 0.010, m["trim"], seg=10))
    rng = [(math.cos(k * 2.4) * (0.05 + 0.035 * k ** 0.5), math.sin(k * 2.4) * (0.05 + 0.03 * k ** 0.5), k) for k in range(34)]
    for x, y, k in rng:  # ayak dibinde sikke yığını
        side = -1 if k % 2 else 1
        c = V((side * 0.36 + x, -0.20 + y, 0.012 + 0.10 * max(0, 1 - math.hypot(x, y) / 0.2)))
        f.add("Body", S.lathe(f"pile{k}", [(0, 0.008), (0.032, 0.008), (0.032, -0.006), (0, -0.006)], c, (math.sin(k * 1.7) * 0.5, math.cos(k * 2.3) * 0.5, 1), m["trim"], seg=8))
    f.arm(1, A.staff(o["hand_r"], o["axis_r"], m, head="none"))
    top = V(o["hand_r"]) + V(o["axis_r"]).normalized() * 1.0  # asanın ucunda dev sikke
    f.arm(1, S.lathe("bigcoin", [(0, 0.016), (0.075, 0.016), (0.082, 0.024), (0.105, 0.022), (0.105, -0.022), (0.082, -0.024), (0.075, -0.016), (0, -0.016)], top, (0, -1, 0.1), m["trim"], seg=18),
          *[S.orb(f"coingem{s}", top + V((0, s * 0.018, 0)), (0.034, 0.012, 0.034), m["ruby"], 8, 5) for s in (-1, 1)])


# ---------------------------------------------------------------- Belphegor

def x_belphegor(f, o, m, face):
    """Tembellik: çökük sırt, koç boynuzu, uykulu gözler, elinde kendi kendine çalışan icat."""
    f.add("Head", A.horns(face, m["bone"], [(0.05, 0.05, 0.05), (0.07, 0.07, -0.02), (0.05, 0.0, -0.10), (0.03, -0.08, -0.06), (0.03, -0.07, 0.03), (0.03, -0.01, 0.05)], r=0.044, a=0.85, t=0.24, seg=8))
    h = V(o["hand_l"]) + V((0, -0.01, 0.075))
    f.arm(-1, S.box("gadget", h, (0.17, 0.13, 0.10), m["trim"], taper=0.9), S.box("screen", h + V((0, -0.066, 0.004)), (0.125, 0.012, 0.062), m["glow"]))
    for k, (x, r) in enumerate(((-0.045, 0.036), (0.035, 0.028))):  # dişliler
        c = h + V((x, 0.0, 0.066))
        f.arm(-1, S.lathe(f"gear{k}", [(0, 0.012), (r, 0.012), (r, -0.012)], c, (0, 0, 1), m["steel"], seg=10), *[S.box(f"tooth{k}{q}", c + V((math.cos(q * TAU / 7), math.sin(q * TAU / 7), 0)) * r, (0.012, 0.012, 0.018), m["steel"], rot=Euler((0, 0, q * TAU / 7)).to_matrix()) for q in range(7)])
    f.arm(-1, S.sweep("steam", [h + V((0.07, 0.02, 0.05)), h + V((0.075, 0.02, 0.12)), h + V((0.105, 0.02, 0.15))], [0.014, 0.014, 0.020], m["trim"], seg=7, sub=2))
    f.arm(1, A.staff(o["hand_r"], o["axis_r"], m, head="gem", L=1.72))
    # boynuna dolanmış yastık gibi yaka ve yırtık atkı
    f.add("Body", S.ring("pillow", (0, 0.03, 1.600), 0.150, 0.058, m["cloak"], (0, -0.25, 1), seg=18, sides=8, wobble=lambda i: 1 + 0.10 * math.sin(i * 2.1)))
    for s in (-1, 1):
        f.add("Body", S.sweep(f"scarf{s}", [(s * 0.10, -0.12, 1.56), (s * 0.13, -0.20, 1.36), (s * 0.10, -0.22, 1.12)], [0.045, 0.050, 0.055], m["cloak"], seg=6, sub=3, flat=0.3, up=(0, -1, 0)))


# ---------------------------------------------------------------- Baal

def head_baal(f, o, m):
    skin = S.mat("baal-hide", (0.42, 0.22, 0.13), "hide", 921, color2=(0.20, 0.09, 0.05))
    dark = S.mat("baal-fur", (0.16, 0.09, 0.06), "hair", 922, 32)
    head, jaw, hinge = D.beast_head("bull", skin, dark, m["bone"], m["eye"], trim=m["trim"])
    f.add("Head", head).add("Jaw", jaw)
    f.pivot["Jaw"] = hinge
    f.add("Body", S.sweep("bneck", [(0, 0.05, 1.55), (0, 0.03, 1.68), (0, 0.0, 1.82)], [0.150, 0.125, 0.105], skin, seg=11, sub=2))
    for k in range(16):  # yele
        a = math.pi + (k / 15 * 2 - 1) * 1.7
        d = V((math.sin(a), -math.cos(a), 0))
        p = V((0, 0.03, 1.74)) + d * 0.11
        f.add("Head", S.sweep(f"mane{k}", [p + V((0, 0, 0.10)), p + d * 0.05, p + d * 0.055 + V((0, 0, -0.17 - 0.04 * (k % 2)))], [0.03, 0.045, 0], dark, seg=5, sub=2, uv=(2, 1)))
    return S.Face((0, -0.022, 1.865), m["skin"])


def x_baal(f, o, m, face):
    """Boğa başlı güneş efendisi: kurs, kurban bıçağı, sunak ateşi."""
    c = V((0, 0.20, 1.98))
    f.add("Head", S.lathe("sundisc", [(0, 0.022), (0.17, 0.020), (0.19, 0.0), (0.17, -0.01), (0, -0.01)], c, (0, -1, 0), m["glow"], seg=26), S.ring("sunrim", c, 0.205, 0.019, m["trim"], (0, 1, 0), seg=26))
    for k in range(16):
        a = k / 16 * TAU
        d = V((math.sin(a), 0, math.cos(a)))
        if d.z > -0.6:
            f.add("Head", S.sweep(f"sunray{k}", [c + d * 0.215, c + d * (0.33 if k % 2 == 0 else 0.28)], [0.030, 0.0], m["trim"], seg=4, sub=1, flat=0.4, up=(0, 1, 0)))
    h, g = V(o["hand_r"]), V(o["axis_r"]).normalized()  # eğri kurban bıçağı
    s = g.cross(V((0, 1, 0))).normalized()
    f.arm(1, S.sweep("khilt", [h - g * 0.09, h + g * 0.07], [0.019, 0.016], m["leather"], seg=7, sub=1), S.orb("kpom", h - g * 0.10, 0.028, m["trim"], 7, 5), S.orb("kguard", h + g * 0.08, (0.055, 0.026, 0.020), m["trim"], 8, 5),
          S.sweep("kblade", [h + g * 0.08, h + g * 0.26 + s * 0.05, h + g * 0.46 + s * 0.045, h + g * 0.66 - s * 0.06, h + g * 0.74 - s * 0.14], [0.034, 0.052, 0.066, 0.045, 0], m["steel"], seg=4, sub=3, flat=0.18, up=(0, 1, 0)))
    b = V(o["hand_l"]) + V((0, -0.01, 0.055))  # sunak kâsesi
    f.arm(-1, S.lathe("bowl", [(0.03, -0.02), (0.04, 0.0), (0.10, 0.03), (0.115, 0.075), (0.10, 0.07), (0.06, 0.03)], b, (0, 0, 1), m["trim"], seg=14))
    for k in range(7):
        a = k * 2.4
        d = V((math.cos(a), math.sin(a), 0)) * (0.05 if k else 0)
        f.arm(-1, S.sweep(f"fire{k}", [b + d + V((0, 0, 0.04)), b + d * 1.2 + V((0, 0, 0.12)), b + d * 0.5 + V((0, 0, 0.23 + 0.04 * (k % 3)))], [0.034, 0.032, 0], m["flame"], seg=5, sub=2, uv=(1, 0.95)))
    f.add("Body", S.ring("torc", (0, 0.01, 1.565), 0.150, 0.021, m["trim"], (0, -0.35, 1), seg=20))
    f.add("Body", S.lathe("pect", [(0, 0.02), (0.05, 0.016), (0.062, 0)], (0, -0.205, 1.47), (0, -1, 0.2), m["trim"], seg=14), S.orb("pectg", (0, -0.228, 1.474), 0.024, m["glow"], 8, 5))
    for s in (-1, 1):  # pazıbent
        sh, g_ = V((s * 0.235 * o["broad"], 0, 1.525)), V(o["hand_r" if s > 0 else "hand_l"])
        f.arm(s, S.ring(f"band{s}", sh.lerp(g_, 0.24) + V((s * 0.055, 0.045, 0)), 0.085, 0.014, m["trim"], g_ - sh, seg=12))


# ---------------------------------------------------------------- Asmodeus

def x_asmodeus(f, o, m, face):
    """Üç baş, alevli kılıç ve Raphael'in zincirlerinin kopuk uçları."""
    f.arm(1, A.sword(o["hand_r"], o["axis_r"], m, L=1.02, w=0.046, flame=m["flame"], guard="claw"))
    f.add("Head", A.horns(face, m["dark"], [(0.03, 0.0, 0.05), (0.02, 0.02, 0.08), (-0.02, 0.02, 0.07)], r=0.030, a=0.6, t=0.22))
    hide = S.mat("asm-hide", (0.56, 0.16, 0.11), "hide", 931, color2=(0.30, 0.05, 0.04))
    fur = S.mat("asm-fur", (0.20, 0.09, 0.08), "hair", 932, 32)
    for s, kind in ((-1, "bull"), (1, "ram")):
        head, jaw, _ = D.beast_head(kind, hide, fur, m["bone"], m["eye"], c=(0, 0, 0))
        k = Matrix.Translation(V((s * 0.285, 0.0, 1.755))) @ Euler((0.05, s * 0.10, s * 0.62)).to_matrix().to_4x4() @ Matrix.Scale(0.74, 4)
        for ob in head + jaw:
            f.add("Head", S.moved(ob, k))
        f.add("Head", S.sweep(f"sneck{s}", [(s * 0.08, 0.05, 1.56), (s * 0.19, 0.045, 1.64), (s * 0.28, 0.02, 1.745)], [0.105, 0.090, 0.075], hide, seg=9, sub=3))
    for s in (-1, 1):
        w = V(o["hand_r" if s > 0 else "hand_l"]) + V((0, 0.055, 0.02))
        f.arm(s, S.ring(f"shackle{s}", w, 0.052, 0.017, m["steel"], (0.1, 1, 0.3), seg=12), A.chain([w + V((0, 0, -0.05)), w + V((s * 0.03, 0.01, -0.20)), w + V((-s * 0.01, 0.02, -0.36))], 0.024, m["steel"], 0.007, 9))
    f.add("Body", A.chain([(-0.24, -0.09, 1.50), (-0.08, -0.215, 1.36), (0.10, -0.20, 1.20), (0.20, -0.10, 1.09)], 0.027, m["steel"], 0.008, 17))


# ---------------------------------------------------------------- Astaroth

def x_astaroth(f, o, m, face):
    """Bilginin efendisi: açık kitap, kola dolanan yılan, alında üçüncü göz, ay tacı."""
    f.add("Head", A.crown(face, m["trim"], m["glow"], n=6, h=0.07))
    c = face.at(0, 0.30, 0.012)
    f.add("Head", S.orb("third", c, (0.026, 0.011, 0.014), m["white"], 8, 5), S.orb("thirdi", c + V((0, -0.009, 0)), (0.010, 0.006, 0.012), m["glow"], 6, 5))
    mc = face.c + V((0, -0.06, 0.245))
    P = []
    for i in range(13):  # hilal
        a = lerp(-2.2, 2.2, i / 12)
        w = 0.026 * math.cos(a / 2.2 * math.pi / 2) + 0.001
        d = V((math.sin(a), 0, -math.cos(a)))
        P.append([mc + d * (0.075 + w * 0.7), mc + d * 0.075 + V((0, -0.010, 0)), mc + d * (0.075 - w), mc + d * 0.075 + V((0, 0.010, 0))])
    f.add("Head", S.grid("moon", P, m["trim"], wrap=True))
    h = V(o["hand_l"]) + V((0, -0.05, 0.10))
    cover, page = S.mat("ast-cover", (0.30, 0.16, 0.44), "cloth", 941, 32, double=True), S.mat("ast-page", (0.94, 0.89, 0.74), "cloth", 942, 32, double=True)
    tilt = Matrix.Translation(h) @ Euler((0.55, 0, 0)).to_matrix().to_4x4()
    for s in (-1, 1):
        for q, (mat, lift, w, d) in enumerate(((cover, 0.0, 0.175, 0.125), (page, 0.014, 0.162, 0.115))):
            P = [[tilt @ V((s * u * w, y, lift + 0.05 * math.sin(u * 2.2) * (1 - 0.3 * u) + 0.01)) for y in (-d, 0, d)] for u in (0, 0.2, 0.45, 0.75, 1)]
            f.arm(-1, S.grid(f"book{s}{q}", P, mat))
        for k in range(4):
            f.arm(-1, S.box(f"line{s}{k}", tilt @ V((s * 0.085, -0.075 + 0.045 * k, 0.074)), (0.085 - 0.02 * (k % 2), 0.010, 0.003), m["glow"], rot=Euler((0.55, 0, 0)).to_matrix()))
    r = V(o["hand_r"])  # yılan
    sh = V((0.235, 0, 1.525))
    el = S.ik(sh, r + V((0, 0.06, 0.02)), 0.295, 0.265, (0.75, 0.6, -0.5))
    pts = []
    for k in range(15):
        t = k / 14
        base = sh.lerp(el, t * 2) if t < 0.5 else el.lerp(r, t * 2 - 1)
        a = t * TAU * 2.4
        pts.append(base + V((math.cos(a) * 0.105, math.sin(a) * 0.09, math.sin(a + 0.6) * 0.03)))
    pts += [r + V((0.03, -0.06, 0.10)), r + V((0.0, -0.05, 0.24)), r + V((-0.02, -0.12, 0.30))]
    f.arm(1, S.sweep("snake", pts, [0.004, 0.014] + [0.024] * 13 + [0.026, 0.024, 0.022], m["green"], seg=7, sub=2))
    t = pts[-1]
    f.arm(1, S.orb("snakeh", t + V((0, -0.030, 0.0)), (0.034, 0.050, 0.022), m["green"], 9, 6), *[S.orb(f"snakee{s}", t + V((s * 0.022, -0.045, 0.014)), 0.009, m["glow"], 6, 4) for s in (-1, 1)])


LORDS = {
    "mammon": dict(seed=301, fat=1.35, broad=1.18, thick=1.25, robe=(0.16, 0.36, 0.20), cloak=(0.48, 0.10, 0.22), armor=(0.92, 0.70, 0.26), trim=(1.0, 0.78, 0.26), skin=(0.82, 0.66, 0.40), hair=(0.26, 0.18, 0.08), leather=(0.52, 0.34, 0.16),
                   wing=(0.62, 0.52, 0.22), wing_tip=(0.90, 0.70, 0.22), wing_cover=(0.34, 0.28, 0.12), eye=(1.0, 0.82, 0.18), glow=(1.0, 0.76, 0.18), halo=None, chest="robe", pauldrons=0, wide=0.8, brace=False, flare=1.18, head="short", span=0.95, lift=0.5,
                   hand_l=(-0.46, -0.32, 1.10), hand_r=(0.50, -0.30, 1.14), face=dict(w=0.122, jaw=-0.02, chin=0.6, nose=1.3, cheek=1.6), extra=x_mammon),
    "belphegor": dict(seed=311, fat=0.45, slouch=0.42, robe=(0.52, 0.42, 0.62), cloak=(0.72, 0.62, 0.48), cape=False, armor=(0.50, 0.44, 0.52), trim=(0.80, 0.62, 0.34), skin=(0.68, 0.60, 0.76), hair=(0.62, 0.56, 0.62), hair_len=0.34, beard=0.24,
                      wing=(0.50, 0.42, 0.56), wing_tip=(0.26, 0.22, 0.34), eye=(0.40, 1.0, 0.75), glow=(0.35, 1.0, 0.72), chest="robe", pauldrons=0, wide=1.3, brace=False, lift=0.10, fold=0.35, span=1.0, lids=0.85, halo=None,
                      hand_l=(-0.30, -0.38, 1.16), open_l=((0, -1, 0.0), (0, 0, 1)), hand_r=(0.38, -0.32, 1.08), axis_r=(0.0, 0.05, 1), face=dict(gaunt=0.6, nose=1.3, brow=1.2), extra=x_belphegor),
    "baal": dict(seed=321, chest="bare", broad=1.24, thick=1.4, robe=(0.74, 0.26, 0.10), cloak=(0.80, 0.40, 0.10), armor=(0.80, 0.52, 0.24), trim=(1.0, 0.72, 0.26), steel=(0.90, 0.78, 0.56), skin=(0.50, 0.28, 0.17), wing=(0.56, 0.30, 0.13), wing_tip=(0.96, 0.52, 0.12),
                 wing_cover=(0.32, 0.16, 0.08), eye=(1.0, 0.55, 0.10), glow=(1.0, 0.56, 0.10), halo=None, brows=False, head="none", custom_head=head_baal, lower="skirt", tabard=True, sleeve=None, pauldrons=0, span=1.10, lift=0.66,
                 hand_r=(0.45, -0.30, 1.16), hand_l=(-0.42, -0.34, 1.18), open_l=((0, -1, 0.1), (0, 0, 1)), head_size=1.12, extra=x_baal),
    "asmodeus": dict(seed=331, broad=1.10, thick=1.15, robe=(0.42, 0.08, 0.08), cloak=(0.30, 0.05, 0.07), armor=(0.60, 0.16, 0.12), trim=(0.46, 0.38, 0.38), steel=(0.62, 0.60, 0.64), skin=(0.80, 0.38, 0.30), hair=(0.12, 0.06, 0.07), wing=(0.42, 0.11, 0.10),
                     wing_tip=(0.90, 0.30, 0.08), wing_cover=(0.24, 0.06, 0.07), eye=(1.0, 0.45, 0.10), glow=(1.0, 0.32, 0.06), halo=None, lower="armor", tabard=True, spikes=0, pauldrons=0, head="short", slant=-0.045, lift=0.70, beard=0.10,
                     hand_r=(0.52, -0.30, 1.12), axis_r=(0.30, -0.12, 1), hand_l=(-0.42, -0.26, 1.08), face=dict(brow=2.0, gaunt=0.7, cheek=1.6, chin=1.5), extra=x_asmodeus),
    "astaroth": dict(seed=341, robe=(0.20, 0.20, 0.46), cloak=(0.15, 0.12, 0.38), trim=(0.76, 0.80, 0.96), armor=(0.42, 0.46, 0.66), skin=(0.72, 0.78, 0.92), hair=(0.90, 0.92, 0.98), hair_len=0.66, wave=0.045, wing=(0.32, 0.36, 0.66), wing_tip=(0.62, 0.74, 1.0),
                     wing_cover=(0.18, 0.20, 0.42), eye=(0.45, 0.72, 1.0), glow=(0.42, 0.68, 1.0), halo=None, chest="robe", pauldrons=0, wide=1.0, brace=False, span=1.0, lift=0.78, tatter=0, green=(0.26, 0.62, 0.40), face=dict(jaw=0.40, brow=0.4, chin=0.8, cheek=1.3),
                     hand_l=(-0.29, -0.33, 1.20), open_l=((0, -1, 0.1), (0, 0, 1)), hand_r=(0.36, -0.28, 1.16), extra=x_astaroth),
}


def build_figure(key):
    A.assemble(key, FALLEN, LORDS[key])


# ---------------------------------------------------------------- Beelzebub

def build_beelzebub(key):
    """Sineklerin efendisi: şiş karın, kürklü göğüs, altı uzuv, petek göz, hortum, çürük taç."""
    f = S.Figure(key)
    shell = S.mat("bz-shell", (0.24, 0.32, 0.20), "hide", 951, color2=(0.10, 0.15, 0.09))
    belly = S.mat("bz-belly", (0.66, 0.68, 0.34), "hide", 952, color2=(0.42, 0.46, 0.18))
    fur = S.mat("bz-fur", (0.17, 0.16, 0.14), "hair", 953, 32)
    chitin = S.mat("bz-chitin", (0.20, 0.18, 0.17), "bone", 954, 32)
    comp = S.mat("bz-eye", (0.86, 0.12, 0.08), "scale", 955, 64, color2=(0.45, 0.02, 0.04), emit=0.5)
    wing = S.mat("bz-wing", (0.74, 0.84, 0.74), "skin", 956, 32, double=True)
    gold = S.mat("bz-gold", (0.72, 0.56, 0.22), "metal", 957, 32, double=True)
    slime = S.glow("glow-bz", (0.62, 1.0, 0.20), 1.0)
    f.add("Body", S.fuse("body", [S.orb("abd", (0, -0.02, 0.93), (0.44, 0.42, 0.43), shell, 16, 12), S.orb("thx", (0, 0.03, 1.40), (0.31, 0.26, 0.25), shell, 14, 10),
                                  *[S.sweep("leg", [(s * 0.20, 0.02, 0.72), (s * 0.31, -0.10, 0.42), (s * 0.27, 0.04, 0.10), (s * 0.29, -0.12, 0.04)], [0.13, 0.085, 0.055, 0.062], shell, seg=9, sub=3) for s in (-1, 1)]],
                                  shell, voxel=0.024, tris=1900, tint=D.shade_body(0.6)))
    for k in range(5):  # karın halkaları
        z = 0.66 + 0.125 * k
        r = math.sqrt(max(0.02, 1 - ((z - 0.93) / 0.43) ** 2))
        f.add("Body", S.loft(f"seg{k}", [(0, -0.03, z - 0.045, 0.435 * r, 0.42 * r), (0, -0.045, z, 0.455 * r + 0.01, 0.45 * r + 0.01), (0, -0.03, z + 0.045, 0.43 * r, 0.415 * r)], belly, seg=24, cap=(False, False), tint=lambda a, t: (lerp(1, 0.55, t),) * 3))
    for k in range(34):  # göğüs kürkü
        a = k * 2.399
        z = 1.30 + 0.27 * ((k * 0.618) % 1)
        q = math.sqrt(max(0.05, 1 - ((z - 1.40) / 0.26) ** 2))
        p = V((math.sin(a) * 0.29 * q, 0.03 - math.cos(a) * 0.245 * q, z))
        d = V((math.sin(a), -math.cos(a), 0))
        f.add("Body", S.sweep(f"fur{k}", [p, p + d * 0.055 + V((0, 0, 0.0)), p + d * 0.075 + V((0, 0, -0.10))], [0.040, 0.036, 0], fur, seg=5, sub=1, uv=(2, 1)))
    for s in (-1, 1):
        for q in range(3):
            c = V((s * 0.29 + (q - 1) * 0.05, -0.16, 0.035))
            f.add("Body", S.sweep(f"toe{s}{q}", [c + V((0, 0.05, 0.02)), c, c + V(((q - 1) * 0.02, -0.07, -0.03))], [0.032, 0.026, 0], chitin, seg=5, sub=1))
        sh, g = V((s * 0.29, 0.0, 1.47)), V((s * 0.46, -0.36, 1.16))
        d = V((s * -0.1, -0.85, 0.15))
        w = g - d.normalized() * 0.07
        el = S.ik(sh, w, 0.30, 0.29, (s, 0.4, -0.3))
        f.arm(s, S.sweep(f"arm{s}", [sh, sh.lerp(el, 0.5), el, el.lerp(w, 0.4), w, g], [0.080, 0.070, 0.045, 0.060, 0.036, 0.036], shell, seg=9, sub=2), S.hand(f"hand{s}", g, d, (0, 0.1, -1), shell, chitin, size=1.25, n=3, curl=0.9, nail=0.06))
        for q in range(4):
            c = el.lerp(w, 0.1 + 0.25 * q)
            f.arm(s, S.sweep(f"bristle{s}{q}", [c + V((s * 0.03, 0.02, -0.02)), c + V((s * 0.11, 0.05, -0.06))], [0.012, 0], chitin, seg=4, sub=1))
        f.pivot["ArmL" if s < 0 else "ArmR"] = sh
        for q, (z, e, t) in enumerate((((1.24), (s * 0.52, -0.22, 1.10), (s * 0.36, -0.50, 0.92)), ((1.14), (s * 0.60, -0.14, 0.88), (s * 0.48, -0.44, 0.66)))):  # böcek kolları
            f.add("Body", S.sweep(f"bug{s}{q}", [(s * 0.26, -0.08, z), e, t, V(t) + V((-s * 0.05, -0.07, -0.05))], [0.034, 0.026, 0.017, 0], chitin, seg=6, sub=2))
        root = V((s * 0.09, 0.20, 1.52))
        for q, (ang, L, W) in enumerate(((34, 1.12, 0.36), (-14, 0.88, 0.30))):  # damarlı kanatlar
            a = math.radians(ang)
            u = V((s * math.cos(a), 0.34, math.sin(a))).normalized()
            v = u.cross(V((0, 1, 0))).normalized() * (1 if s > 0 else -1)
            v = v if v.z > 0 else -v
            prof = [(0, 0.05), (0.15, 0.35), (0.4, 0.82), (0.7, 1.0), (0.9, 0.72), (1.0, 0.25)]
            ed = lambda t, w, x: root + u * L * t + v * (x * W * w * (0.42 if x > 0 else 0.62)) + V((0, 0.03 * math.sin(t * 9 + x * 4), 0))
            f.wing(s, S.grid(f"iwing{q}", [[ed(t, w, x) for x in (-1, -0.5, 0, 0.5, 1)] for t, w in prof], wing, tint=lambda i, j: (1.0, 1.0, 1.0) if 0 < i < 5 else (0.7, 0.75, 0.6)))
            for x in (-0.95, -0.35, 0.3, 0.95):
                f.wing(s, S.sweep(f"vein{q}{x}", [ed(t, w, x) for t, w in prof], [0.014, 0.013, 0.011, 0.009, 0.006, 0.002], chitin, seg=4, sub=1))
            for i in (2, 3):
                f.wing(s, S.sweep(f"cross{q}{i}", [ed(*prof[i], x) for x in (-0.95, -0.35, 0.3, 0.95)], [0.006] * 4, chitin, seg=3, sub=1))
        f.pivot["WingL" if s < 0 else "WingR"] = root
    c = V((0, -0.10, 1.76))
    f.add("Head", S.orb("skull", c, (0.150, 0.145, 0.145), shell, 14, 10), S.sweep("neck", [(0, 0.0, 1.56), (0, -0.05, 1.68)], [0.13, 0.11], fur, seg=9, sub=1))
    for s in (-1, 1):
        f.add("Head", S.orb(f"ceye{s}", c + V((s * 0.118, -0.050, 0.035)), (0.100, 0.115, 0.128), comp, 14, 11), S.ring(f"rim{s}", c + V((s * 0.095, -0.03, 0.03)), 0.118, 0.014, chitin, (s, -0.35, 0.15), seg=16))
        f.add("Head", S.sweep(f"ant{s}", [c + V((s * 0.03, -0.12, 0.11)), c + V((s * 0.07, -0.21, 0.19)), c + V((s * 0.13, -0.27, 0.17))], [0.013, 0.010, 0.003], chitin, seg=5, sub=3))
        f.add("Jaw", S.sweep(f"mand{s}", [c + V((s * 0.075, -0.10, -0.085)), c + V((s * 0.095, -0.19, -0.13)), c + V((s * 0.02, -0.235, -0.165))], [0.030, 0.024, 0], chitin, seg=6, sub=3))
    f.add("Jaw", S.sweep("proboscis", [c + V((0, -0.10, -0.07)), c + V((0, -0.17, -0.13)), c + V((0, -0.19, -0.22)), c + V((0, -0.215, -0.29))], [0.045, 0.034, 0.028, 0.046], fur, seg=8, sub=3), S.orb("sponge", c + V((0, -0.218, -0.30)), (0.052, 0.050, 0.020), chitin, 9, 5),
          *[S.sweep(f"drip{k}", [c + V((x, -0.222, -0.31)), c + V((x, -0.222, -0.31 - l))], [0.010, 0.013], slime, seg=5, sub=1) for k, (x, l) in enumerate(((-0.022, 0.07), (0.012, 0.13), (0.032, 0.05)))])
    fc = S.Face(c + V((0, 0.02, 0.005)), shell, w=0.115, d=0.115, h=0.145)
    f.add("Head", A.crown(fc, gold, slime, n=8, h=0.12))
    f.pivot["Jaw"], f.pivot["Head"] = c + V((0, -0.08, -0.07)), V((0, -0.02, 1.62))
    f.finish()


# ---------------------------------------------------------------- Satan

def build_satan(key):
    """Ayartıcı: kangal kuyruk, insan gövdesi, açılmış kobra yakası, uzatılan elma."""
    f = S.Figure(key)
    scale = S.mat("st-scale", (0.20, 0.46, 0.26), "scale", 961, color2=(0.62, 0.56, 0.20))
    plate = S.mat("st-plate", (0.80, 0.74, 0.46), "bone", 962, 32)
    gold = S.mat("st-gold", (0.95, 0.72, 0.28), "metal", 963, 32, double=True)
    apple = S.mat("st-apple", (0.88, 0.09, 0.08), "metal", 964, 32)
    leaf = S.mat("st-leaf", (0.36, 0.66, 0.20), "cloth", 965, 16, double=True)
    bone = S.mat("st-bone", (0.92, 0.87, 0.74), "bone", 966, 32)
    tongue = S.mat("st-tongue", (0.80, 0.12, 0.18), "skin", 967, 16)
    eye = S.glow("glow-st", (1.0, 0.82, 0.10), 1.6)
    pts, rad = [], []
    n = 34
    for k in range(n):  # tek parça kangal
        t = k / (n - 1)
        a = -0.6 + t * TAU * 2.15
        r = lerp(0.50, 0.17, t ** 1.25)
        pts.append(V((math.cos(a) * r, 0.10 + math.sin(a) * r * 0.92, 0.03 + 0.10 * min(1, t * 2.2) + 0.40 * t ** 1.6)))
        rad.append(lerp(0.016, 0.140, min(1, t * 1.7) ** 0.8))
    pts += [V((0.05, 0.10, 0.74)), V((0, 0.03, 0.92)), V((0, 0.0, 1.06))]
    rad += [0.150, 0.158, 0.155]
    f.add("Body", S.sweep("coil", pts, rad, scale, seg=12, sub=2))
    f.add("Body", S.loft("torso", [(0, 0.0, 1.00, 0.158, 0.145), (0, 0.0, 1.14, 0.150, 0.122), (0, 0.0, 1.28, 0.180, 0.130), (0, 0.0, 1.42, 0.235, 0.155), (0, 0.005, 1.52, 0.240, 0.140), (0, 0.01, 1.60, 0.150, 0.105), (0, 0.0, 1.70, 0.078, 0.078)], scale, seg=20, sub=3,
                              bump=lambda p, a, t: (0, -0.030 * gauss(abs(p.x) - 0.10, 0.075) * gauss(p.z - 1.44, 0.065) if math.cos(a) > 0 else 0, 0)))
    for k in range(13):  # karın plakaları
        z = 0.84 + k * 0.058
        w = 0.082 + 0.018 * math.sin(k * 0.5)
        y = -0.150 + 0.020 * gauss(z - 1.16, 0.12) - 0.012 * gauss(z - 1.45, 0.1) + (0.03 if z < 0.9 else 0)
        f.add("Body", S.sweep(f"plate{k}", [(-w, y + 0.032, z + 0.012), (0, y - 0.008, z), (w, y + 0.032, z + 0.012)], [0.020, 0.034, 0.020], plate, seg=6, sub=2, flat=0.5, up=(0, -0.4, 1)))
    f.add("Body", S.ring("collar", (0, 0.005, 1.585), 0.150, 0.018, gold, (0, -0.3, 1), seg=20), S.orb("collargem", (0, -0.150, 1.535), (0.022, 0.012, 0.030), eye, 7, 5))
    for s in (-1, 1):
        sh = V((s * 0.245, 0.0, 1.525))
        g = V((-0.34, -0.42, 1.30)) if s < 0 else V((0.42, -0.26, 1.10))
        d = V((0.1, -1, 0.05)) if s < 0 else V((0.15, -0.8, -0.25))
        w = g - d.normalized() * 0.065
        el = S.ik(sh, w, 0.295, 0.28, (s * 0.8, 0.5, -0.5))
        f.arm(s, S.sweep(f"arm{s}", [sh, sh.lerp(el, 0.45), el, el.lerp(w, 0.35), w, g], [0.080, 0.074, 0.050, 0.058, 0.034, 0.034], scale, seg=10, sub=2),
              S.hand(f"hand{s}", g, d, (0, 0, 1) if s < 0 else (-0.4, 0, -1), scale, bone, size=1.12, curl=0.5 if s < 0 else 0.7), S.ring(f"bang{s}", el.lerp(w, 0.8), 0.047, 0.011, gold, w - el, seg=12), S.ring(f"bang2{s}", sh.lerp(el, 0.62), 0.077, 0.012, gold, el - sh, seg=12))
        f.add("Body", S.orb(f"delt{s}", sh + V((s * 0.005, 0, 0.005)), (0.098, 0.095, 0.098), scale, 10, 8))
        f.pivot["ArmL" if s < 0 else "ArmR"] = sh
    h = V((-0.335, -0.445, 1.405))
    f.arm(-1, S.orb("apple", h, (0.084, 0.084, 0.078), apple, 14, 10, bump=lambda d: 1 - 0.30 * max(0, d.z) ** 8 - 0.12 * max(0, -d.z) ** 8), S.sweep("stem", [h + V((0, 0, 0.045)), h + V((0.008, 0, 0.115))], [0.007, 0.006], leaf, seg=5, sub=1),
          S.feather("leaf", h + V((0.005, 0, 0.09)), V((0.8, -0.2, 0.35)), 0.095, 0.05, V((0, -0.4, 1)), leaf, (1, 1, 1), (0.8, 0.9, 0.7)))
    # yılan başı
    c = V((0, -0.06, 1.86))
    f.add("Head", S.sweep("neck", [(0, 0.0, 1.62), (0, 0.02, 1.74), (0, -0.01, 1.84)], [0.080, 0.082, 0.090], scale, seg=11, sub=2),
          S.sweep("skull", [c + V((0, 0.10, 0.0)), c + V((0, 0.03, 0.025)), c + V((0, -0.08, 0.015)), c + V((0, -0.19, -0.015)), c + V((0, -0.235, -0.022))], [0.070, 0.128, 0.118, 0.072, 0.030], scale, seg=14, sub=3, flat=0.62),
          S.orb("mouthvoid", c + V((0, -0.09, -0.046)), (0.085, 0.120, 0.020), S.dark(), 9, 5))
    f.add("Jaw", S.sweep("jaw", [c + V((0, 0.02, -0.062)), c + V((0, -0.09, -0.074)), c + V((0, -0.20, -0.066))], [0.082, 0.076, 0.034], plate, seg=11, sub=3, flat=0.36),
          S.sweep("tongue", [c + V((0, -0.14, -0.046)), c + V((0, -0.27, -0.055)), c + V((0, -0.34, -0.09))], [0.013, 0.010, 0.008], tongue, seg=5, sub=2, flat=0.5), *[S.sweep(f"fork{s}", [c + V((0, -0.335, -0.088)), c + V((s * 0.028, -0.385, -0.125))], [0.007, 0], tongue, seg=4, sub=1) for s in (-1, 1)])
    for s in (-1, 1):
        e = c + V((s * 0.083, -0.100, 0.040))
        f.add("Head", S.orb(f"eye{s}", e, (0.024, 0.032, 0.024), eye, 9, 7), S.orb(f"slit{s}", e + V((s * 0.019, -0.016, 0.002)), (0.007, 0.007, 0.021), S.dark(), 5, 5), S.sweep(f"brow{s}", [c + V((s * 0.040, -0.165, 0.052)), c + V((s * 0.092, -0.105, 0.076)), c + V((s * 0.118, -0.015, 0.075))], [0.010, 0.020, 0.006], scale, seg=5, sub=2, tint=lambda t: (0.55, 0.6, 0.5)))
        f.add("Head", S.sweep(f"fang{s}", [c + V((s * 0.042, -0.180, -0.035)), c + V((s * 0.044, -0.195, -0.080)), c + V((s * 0.042, -0.180, -0.115))], [0.011, 0.008, 0], bone, seg=5, sub=2))
        f.add("Head", S.sweep(f"horn{s}", [c + V((s * 0.075, 0.03, 0.075)), c + V((s * 0.10, 0.06, 0.15)), c + V((s * 0.07, 0.07, 0.235))], [0.024, 0.017, 0], bone, seg=6, sub=3))

    def hood_pt(i, j, back=0.0):
        u, v = j / 14 * 2 - 1, i / 9
        w = 0.36 * math.sin(math.pi * (0.10 + 0.80 * v)) ** 0.8 * (1.0 if v < 0.6 else 1 - 0.25 * (v - 0.6))
        z = lerp(2.17, 1.50, v) - 0.10 * u * u * (1 - v)
        return V((u * w, 0.085 - 0.13 * u * u + 0.05 * math.sin(v * math.pi) + back, z))

    def pattern(i, j):  # gözlük deseni
        u, v = j / 14 * 2 - 1, i / 9
        if abs(u) > 0.9:
            return (1.0, 0.85, 0.35)
        k = math.hypot((abs(u) - 0.50) * 1.1, (v - 0.42) * 1.7)
        return (0.12, 0.08, 0.08) if k < 0.13 else (1.0, 0.75, 0.30) if k < 0.30 else (0.30, 0.42, 0.20)

    hood_m = S.mat("st-hood", (0.95, 0.92, 0.80), "scale", 968, 64, color2=(0.95, 0.92, 0.80), emit=0.0, double=True)
    f.add("Head", S.grid("cobra", [[hood_pt(i, j) for j in range(15)] for i in range(10)], hood_m, tint=pattern), S.grid("cobraback", [[hood_pt(i, j, 0.012) for j in range(15)] for i in range(10)], scale))
    f.pivot["Head"], f.pivot["Jaw"] = V((0, 0.0, 1.68)), c + V((0, 0.03, -0.05))
    f.finish()


BUILDERS = {**{k: build_figure for k in LORDS}, "beelzebub": build_beelzebub, "satan": build_satan}

if __name__ == "__main__":
    S.run(BUILDERS)
