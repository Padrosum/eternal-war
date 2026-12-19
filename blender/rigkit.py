"""İblis iskelet yardımcıları (Necrom demons.py başından): diş, göz, boynuz,
pençe ve Body/Head/Arm eklemleri."""

import math
import os
import random
import re
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import ps2  # noqa: E402

V = Vector

# Kol eklemleri için omuz noktaları: limb() ile kurulan her "arm…" kolunun ilk noktası.
SHOULDERS = {}
_limb = ps2.limb


def _limb_rec(name, pts, radii, material, parent=None, seg=6):
    if name.startswith("arm"):
        SHOULDERS[name] = V(pts[0])
    return _limb(name, pts, radii, material, parent, seg)


ps2.limb = _limb_rec

# Kola bağlı sayılan parçalar: kol, parmak, pençe, yumruk ve elde tutulanlar.
ARM_PART = re.compile(r"^(arm|fng|cl-?\d|fist|handle|cleaver|femur|staff)")
# Kanat parçaları (kemik, parmak, pençe, zar): WingL/WingR eklemine.
WING_PART = re.compile(r"^(wbone|wb-?1|wf-?1|wclaw|wing)")
# Alt çene ve alt dişler: Head'in altındaki Jaw eklemine.
JAW_PART = re.compile(r"^(jaw$|tl\d)")


def _verts(objects):
    bpy.context.view_layer.update()
    return [o.matrix_world @ v.co for o in objects for v in o.data.vertices]


# ---------------------------------------------------------------- yardımcılar

def teeth(name, center, width, n, length, mat, down=True, depth=0.0, curve=0.0):
    """Ağız çizgisi boyunca sivri diş sırası."""
    out = []
    c = V(center)
    for i in range(n):
        t = i / max(1, n - 1) - 0.5
        p = c + V((t * width, -curve * (0.25 - t * t) + depth, 0))
        L = length * (0.6 + 0.4 * (1 - abs(t) * 1.6)) if n > 2 else length
        tip = p + V((0, -0.004, -L if down else L))
        out.append(ps2.spike(f"{name}{i}", p, tip, width / n * 0.55, mat, seg=3))
    return out


def eye(name, loc, r, mat):
    return ps2.ball(name, loc, (r, r * 0.7, r * 0.8), mat, seg=6, rings=4)


def horn(name, base, dirs, r0, mat, seg=5):
    """Kıvrık boynuz: dirs adım vektörleri, yarıçap uca doğru incelir."""
    pts = [V(base)]
    for d in dirs:
        pts.append(pts[-1] + V(d))
    n = len(pts) - 1
    radii = [r0 * (1 - k / n) + 0.003 for k in range(n + 1)]
    radii[-1] = 0.0
    return ps2.limb(name, pts, radii, mat, seg=seg)


def finger_claws(name, wrist, forward, spread, length, n, skin, claw):
    out = []
    w = V(wrist)
    f = V(forward).normalized()
    side = f.cross(V((0, 0, 1))).normalized()
    for i in range(n):
        t = (i / max(1, n - 1) - 0.5) * spread
        d = (f + side * t).normalized()
        knuckle = w + d * length * 0.6
        out.append(ps2.tube(f"{name}{i}", w, knuckle, 0.012, 0.009, skin, seg=4))
        out.append(ps2.spike(f"{name}c{i}", knuckle, knuckle + (d + V((0, 0, -0.6))).normalized() * length * 0.55,
                             0.009, claw, seg=3))
    return out


def _centroid_x(ob):
    me = ob.data
    if not me.vertices:
        return ob.location.x
    return sum((ob.matrix_world @ v.co).x for v in me.vertices) / len(me.vertices)


def rig(root, body_parts, head_parts, neck, jaw_parts=None, jaw_at=None, arms=True):
    """Body örgüsü, Head eklemi, isteğe bağlı Jaw ve ArmL/ArmR eklemleri.
    Kol parçaları adlarından tanınır (ARM_PART) ve ağırlık merkezinin
    yanına göre sola/sağa ayrılır; eklem o yandaki en yüksek omuzdadır.
    Kanatlar (WING_PART) WingL/WingR eklemine, gövdeye en yakın noktadan;
    alt çene (JAW_PART) verilmediyse adından bulunur, menteşe arka üst köşesinde."""
    wings = {"L": [], "R": []}
    keep = []
    for ob in body_parts:
        if ob is not None and WING_PART.match(ob.name):
            wings["L" if _centroid_x(ob) < 0 else "R"].append(ob)
        else:
            keep.append(ob)
    body_parts = keep
    for side, parts in wings.items():
        if not parts:
            continue
        at = min(_verts(parts), key=lambda v: abs(v.x))
        pv = ps2.pivot(f"Wing{side}", at, root)
        ps2.parent_keep(ps2.join(f"Wing{side}Mesh", parts), pv)
    if jaw_parts is None:
        jaw_parts = [o for o in head_parts if o is not None and JAW_PART.match(o.name)]
        head_parts = [o for o in head_parts if o not in jaw_parts]
        if jaw_parts:
            vs = _verts(jaw_parts)
            jaw_at = V((0, max(v.y for v in vs), max(v.z for v in vs)))
    if arms:
        sides = {"L": [], "R": []}
        rest = []
        for ob in body_parts:
            if ARM_PART.match(ob.name):
                sides["L" if _centroid_x(ob) < 0 else "R"].append(ob)
            else:
                rest.append(ob)
        for side, parts in sides.items():
            shoulders = [p for n, p in SHOULDERS.items() if (p.x < 0) == (side == "L")]
            if not parts or not shoulders:
                rest += parts
                continue
            at = max(shoulders, key=lambda p: p.z)
            pv = ps2.pivot(f"Arm{side}", at, root)
            am = ps2.join(f"Arm{side}Mesh", parts)
            ps2.parent_keep(am, pv)
        body_parts = rest
    SHOULDERS.clear()
    body = ps2.join("Body", body_parts, root)
    head = ps2.pivot("Head", neck, root)
    hm = ps2.join("HeadMesh", head_parts)
    ps2.parent_keep(hm, head)
    if jaw_parts:
        jaw = ps2.pivot("Jaw", jaw_at, None)
        ps2.parent_keep(jaw, head)
        jm = ps2.join("JawMesh", jaw_parts)
        ps2.parent_keep(jm, jaw)
    return body


