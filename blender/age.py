"""İkinci Çağ kıyı kentleri, insan piyadeleri ve Nephilim."""
import math
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import angels
import lib
import ps2
import sculpt as S
import tiles
from mathutils import Matrix, Vector

def x_guard(f, o, m, face):
    f.add("Head", angels.plume(face, m["feather"], (0.20, 0.42, 0.66), (0.08, 0.18, 0.34)))
    f.arm(1, angels.spear(o["hand_r"], o["axis_r"], m))
    f.arm(-1, angels.round_shield(o["hand_l"], m, emblem="cross"))


def x_archer(f, o, m, face):
    f.arm(-1, angels.bow(o["hand_l"], m))
    f.arm(1, angels.arrow(o["hand_r"], o["axis_r"], m))
    f.add("Body", angels.quiver(m))


def x_nephilim(f, o, m, face):
    """Melekle insanın çocuğu dev: hayvan postu, dövmeler, taş topuz."""
    f.add("Head", angels.horns(face, m["bone"], [(0.05, 0.0, 0.03), (0.05, 0.01, 0.06), (0.01, -0.02, 0.08)], r=0.034, a=0.9))
    h, g = Vector(o["hand_r"]), Vector(o["axis_r"]).normalized()
    f.arm(1, S.sweep("club", [h - g * 0.42, h, h + g * 0.45, h + g * 0.80, h + g * 0.98], [0.022, 0.026, 0.040, 0.075, 0.05], m["wood"], seg=9, sub=2))
    for k in range(9):
        d = Matrix.Rotation(k * 2.4, 3, g) @ g.orthogonal().normalized()
        b = h + g * (0.52 + 0.045 * k) + d * 0.045
        f.arm(1, S.sweep(f"spike{k}", [b, b + d * 0.10 + g * 0.02], [0.026, 0], m["bone"], seg=5, sub=1))
    for k in range(24):  # omuzdan sarkan post
        a = -2.6 + k / 23 * 3.6
        p = Vector((-0.10 + math.cos(a) * 0.27, 0.01 + math.sin(a) * 0.16, 1.60 - 0.03 * (k % 2)))
        d = Vector((math.cos(a), math.sin(a), 0))
        f.add("Body", S.sweep(f"pelt{k}", [p, p + d * 0.05 + Vector((0, 0, -0.07)), p + d * 0.045 + Vector((0, 0, -0.20 - 0.05 * (k % 3)))], [0.055, 0.058, 0], m["hair"], seg=5, sub=2, uv=(2, 1)))
    for s in (-1, 1):  # ışıyan büyü dövmeleri (Azazel'in öğrettiği)
        for q in range(3):
            f.add("Body", S.sweep(f"tattoo{s}{q}", [(s * (0.05 + 0.045 * q), -0.158 + 0.012 * q, 1.27 - 0.05 * q), (s * (0.09 + 0.045 * q), -0.150 + 0.022 * q, 1.22 - 0.05 * q)], [0.007, 0.002], m["glow"], seg=4, sub=1))


def citadel(i):
    lib.reset()
    root = lib.empty('city')
    stone = ps2.tmat('limestone', tiles.tex_rock(7, (0.68, 0.59, 0.44)))
    roof = ps2.flat('clay', (0.52, 0.12, 0.045))
    slit = ps2.flat('slit', (0.09, 0.05, 0.03))
    road = ps2.tmat('road', tiles.tex_marble_tiles(11))
    for part in [tiles.prism('base', tiles.R, -0.25, 0, stone), tiles.cap('street',tiles.R,0.003,road),tiles.underside('rock',9,stone)]:
        part.parent = root
    for j,x in enumerate([-0.52,0.52]):
        y = 0.23
        h = 0.78 + 0.22*((i+j)%2)
        ps2.tube('tower',(x,y,0),(x,y,h),0.24,0.19,stone,root,seg=8)
        ps2.spike('roof',(x,y,h),(x,y,h+0.31),0.27,roof,root,seg=8)
        for z in (0.28,0.58):
            ps2.box('window',(x,y-0.2,z),(0.05,0.04,0.11),slit,root)
    ps2.box('wall',(0,0.53,0.22),(0.94,0.14,0.44),stone,root)
    for j in range(5):
        ps2.box('merlon',(-0.4+j*0.2,0.53,0.49),(0.105,0.14,0.1),stone,root)
    lib.export_glb(os.path.join(lib.MODELS,'tiles',f'city_{i}.glb'),root)

SOLDIERS = {
    "human_guard": dict(seed=501, wings=0, halo=None, helm="open", lower="skirt", armor=(0.70, 0.47, 0.24), trim=(0.88, 0.68, 0.34), robe=(0.80, 0.74, 0.60), cloak=(0.16, 0.34, 0.52), cape_hem=0.5, cape_flare=0.75, skin=(0.76, 0.54, 0.40),
                        hair=(0.20, 0.13, 0.08), eye=(0.30, 0.20, 0.12), glow=(0.85, 0.62, 0.26), beard=0.08, pauldrons=2, extra=x_guard),
    "human_archer": dict(seed=511, wings=0, halo=None, hood=True, chest="cuirass", muscle=0.2, armor=(0.48, 0.31, 0.18), trim=(0.62, 0.50, 0.30), robe=(0.36, 0.52, 0.30), cloak=(0.22, 0.38, 0.20), cape_hem=0.7, cape_flare=0.7, cape_trim=False,
                         lower="tunic", skirt=0.28, skin=(0.76, 0.54, 0.40), hair=(0.20, 0.13, 0.08), eye=(0.30, 0.20, 0.12), glow=(0.85, 0.80, 0.55), pauldrons=0, hand_l=(-0.37, -0.32, 1.18), hand_r=(0.36, -0.16, 1.04), axis_r=(0.1, -0.75, 0.55), extra=x_archer),
    "nephilim": dict(seed=521, wings=0, halo=None, chest="bare", broad=1.34, thick=1.5, sleeve=None, lower="bare", skirt=0.36, cloak=None, armor=(0.46, 0.36, 0.32), trim=(0.66, 0.50, 0.32), robe=(0.44, 0.26, 0.14), leather=(0.38, 0.24, 0.15),
                     skin=(0.66, 0.46, 0.36), hair=(0.32, 0.17, 0.09), hair_len=0.30, beard=0.17, eye=(1.0, 0.55, 0.15), glow=(1.0, 0.48, 0.12), whites=False, pauldrons=0, hand_r=(0.50, -0.30, 1.10), hand_l=(-0.50, -0.24, 1.04),
                     face=dict(brow=2.0, chin=1.6, jaw=0.18), slant=-0.03, head_size=1.06, extra=x_nephilim),
}

for key, recipe in SOLDIERS.items():
    if os.environ.get("EW_ONLY", key) == key:
        angels.assemble(key, recipe)
if not os.environ.get("EW_ONLY"):
    for v in range(2):
        citadel(v)
