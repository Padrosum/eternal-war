"""Karakter heykel kiti: üst üste binen küre ve kutular yerine kesintisiz
yüzeyler. Her şey ızgaradan (satır × sütun nokta) kurulur: gövde ve cüppe
kesit kesit (loft), kol, boynuz ve saç yol boyunca (sweep), yüz ise
kaş, burun, göz çukuru ve çene kabartılarıyla tek örgü (Face).

Renk iki katmandır: 64 piksellik doku (PS2 keskin örnekleme) ve köşe rengi
"Col" (tüy ucu geçişi, yüz boyası, pişmiş kapalılık gölgesi). glTF'e COLOR_0
olarak çıkar, Bevy ikisini çarpar.

Eksen lib ile aynı: Z yukarı, yüz -Y'ye. s = -1 sol eklem (ArmL, WingL).
Oyunun aradığı düğümler: Head, Jaw, ArmL/ArmR, WingL/WingR.
"""

import math
import os
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import ps2  # noqa: E402

V = Vector
TAU = math.tau


def gauss(x, s):
    return math.exp(-(x / s) ** 2)


def lerp(a, b, t):
    return a + (b - a) * t


def smoothstep(a, b, x):
    t = min(1.0, max(0.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


# ---------------------------------------------------------------- dokular

def _fbm(u, v, seed, base, octaves=3):
    """ps2.fbm'in numpy hâli: döşenebilir gürültü, 0..1."""
    total, norm, amp = 0.0, 0.0, 1.0
    for o in range(octaves):
        p = base * 2 ** o
        g = np.random.default_rng(seed * 101 + o).random((p, p))
        x, y = u * p, v * p
        i, j = np.floor(x).astype(int), np.floor(y).astype(int)
        fx, fy = x - i, y - j
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        i0, i1, j0, j1 = i % p, (i + 1) % p, j % p, (j + 1) % p
        a = g[i0, j0] * (1 - fx) + g[i1, j0] * fx
        b = g[i0, j1] * (1 - fx) + g[i1, j1] * fx
        total = total + (a * (1 - fy) + b * fy) * amp
        norm += amp
        amp *= 0.5
    return total / norm


def _paint(name, color, kind, seed, size, color2):
    u, v = np.meshgrid(np.arange(size) / size, np.arange(size) / size)
    n = _fbm(u, v, seed, 4)
    c = np.array(color)[None, None, :]
    c2 = np.array(color2 if color2 else [x * 0.55 for x in color])[None, None, :]
    k = 0.88 + 0.24 * n
    t = np.zeros_like(u)
    if kind == "cloth":  # dikey dokuma, yumuşak leke
        k = 0.9 + 0.16 * n + 0.04 * np.sin(u * TAU * 16)
    elif kind == "metal":  # fırça izi
        k = 0.84 + 0.2 * _fbm(u, v * 0.0, seed, 8) + 0.16 * n
    elif kind == "scale":  # pul sıraları
        row = np.floor(v * 10)
        x = (u * 10 + (row % 2) * 0.5) % 1.0 - 0.5
        y = (v * 10) % 1.0
        edge = np.sqrt((x * 1.7) ** 2 + (y - 0.1) ** 2)
        k = np.where(edge > 0.82, 0.6, 1.08 - 0.3 * y) * (0.88 + 0.24 * n)
        t = np.where(_fbm(u, v, seed + 7, 5, 2) > 0.64, 0.7, 0.0)
    elif kind == "hide":  # benekli deri
        k = 0.78 + 0.44 * n
        t = np.clip((_fbm(u, v, seed + 7, 6, 2) - 0.58) * 4, 0, 0.7)
    elif kind == "hair":  # boyuna tel (v boyunca)
        k = 0.72 + 0.5 * _fbm(u, v * 0.0, seed, 16, 1) + 0.08 * n
    elif kind == "bone":
        k = 0.82 + 0.3 * n
        t = np.where(np.abs(_fbm(u, v, seed + 3, 3) - 0.5) < 0.015, 0.8, 0.0)
    elif kind == "feather":  # orta sap ve eğik teller
        x = np.abs(u - 0.5)
        k = 0.95 + 0.05 * np.sin((v * 6 + x * 4) * TAU)
        k = np.where(x < 0.05, 0.8, k)
        t = np.clip((v - 0.3) / 0.7, 0, 1)
        t = t * t * (3 - 2 * t)  # kök renginden uç rengine
    elif kind == "flame":  # kökte sarı, uçta kızıl
        t = np.clip(v * 1.25 - 0.1 + (n - 0.5) * 0.3, 0, 1)
        k = 1.0
    if np.ndim(k) == 0:
        k = np.full_like(u, k)
    rgb = np.clip((c + (c2 - c) * t[..., None]) * k[..., None], 0, 1)
    px = np.ones((size, size, 4), dtype=np.float32)
    px[..., :3] = rgb
    img = bpy.data.images.new(name, size, size, alpha=False)
    img.pixels.foreach_set(px.ravel())
    img.pack()
    return img


def mat(name, color, kind="skin", seed=1, size=64, color2=None, emit=0.17, double=False):
    """Dokulu malzeme (renk sRGB). emit: doku kendi rengiyle hafifçe ışır; oyunda
    güneş arkada kalınca birlikler kararmasın diye dolgu ışığı yerine geçer."""
    found = bpy.data.materials.get(name)
    if found:
        return found
    metal = kind == "metal"
    return ps2.tmat(name, _paint(name, color, kind, seed, size, color2), emit="tex" if emit else None,
                    strength=emit or 1.0, double=double, rough=0.38 if metal else 0.9, metal=0.45 if metal else 0.0)


def glow(name, color, strength=1.6):
    c = tuple(x ** 2.2 for x in color)  # sRGB -> doğrusal; zemin koyu ki ışıkta beyaza patlamasın
    return ps2.flat(name, tuple(x * 0.25 for x in c), emit=c, strength=strength, double=True)


def dark(name="void"):
    return ps2.flat(name, (0.012, 0.006, 0.008), double=True)


# ---------------------------------------------------------------- örgü

def grid(name, P, material, wrap=False, tint=None, keep=None, uv=None, cap=(False, False)):
    """P[satır][sütun] noktalarından yüzey. tint(i, j) -> renk çarpanı,
    keep(i, j) -> yüz kalsın mı, uv = (u tekrarı, v tekrarı) ya da None
    (dünya ölçeğinde kutu izdüşümü)."""
    R, C = len(P), len(P[0])
    bm = bmesh.new()
    col = bm.verts.layers.float_color.new("Col")
    uvl = bm.loops.layers.uv.new("UVMap")
    vs = []
    for i, row in enumerate(P):
        line = []
        for j, p in enumerate(row):
            v = bm.verts.new(p)
            v[col] = (*(tint(i, j) if tint else (1, 1, 1)), 1.0)
            line.append(v)
        vs.append(line)
    for i in range(R - 1):
        for j in range(C if wrap else C - 1):
            if keep and not keep(i, j):
                continue
            k = (j + 1) % C
            f = bm.faces.new((vs[i][j], vs[i][k], vs[i + 1][k], vs[i + 1][j]))
            if uv:
                w = C if wrap else C - 1
                for lp, (a, b) in zip(f.loops, ((j, i), (j + 1, i), (j + 1, i + 1), (j, i + 1))):
                    lp[uvl].uv = (a / w * uv[0], b / (R - 1) * uv[1])
    for end, row in ((0, vs[0]), (1, vs[-1])):
        if cap[end] and wrap:
            c = bm.verts.new(sum((v.co for v in row), V()) / C)
            c[col] = row[0][col]
            for j in range(C):
                bm.faces.new((c, row[j], row[(j + 1) % C]))
    bm.verts.ensure_lookup_table()
    loose = [v for v in bm.verts if not v.link_faces]
    bmesh.ops.delete(bm, geom=loose, context="VERTS")
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bmesh.ops.dissolve_degenerate(bm, dist=1e-6, edges=bm.edges)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return _object(name, bm, material, box=uv is None)


def _object(name, bm, material, box=True):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    me.materials.append(material)
    if box:
        ps2.box_uv(ob, 1.7)
    return ob


def tinted(ob, fn):
    """Köşe rengini fn(konum, normal) ile çarpar."""
    me = ob.data
    for v, c in zip(me.vertices, me.attributes["Col"].data):
        m = fn(v.co, v.normal)
        c.color = (c.color[0] * m[0], c.color[1] * m[1], c.color[2] * m[2], 1.0)
    return ob


def moved(ob, m):
    ob.data.transform(m)
    ob.data.update()
    return ob


def loft(name, rings, material, seg=14, fold=None, tint=None, cap=(True, True), uv=None, bump=None, sub=1):
    """Yatay kesitler: (merkez x, y, z, yarıçap x, y[, köşelilik]). Kesitler
    eğriyle ara doldurulur. fold(açı, t) yarıçap çarpanı, bump(p, açı, t) kayma.
    Açı 0 önde (-Y), pozitif +X'e."""
    rows = spline([tuple(r) + (2.0,) * (6 - len(r)) for r in rings], sub)
    P, n = [], len(rows) - 1
    for i, (cx, cy, cz, rx, ry, pw) in enumerate(rows):
        line = []
        for j in range(seg):
            a = j / seg * TAU
            s, c = math.sin(a), math.cos(a)
            e = 2.0 / pw
            x = math.copysign(abs(s) ** e, s) * rx
            y = -math.copysign(abs(c) ** e, c) * ry
            k = fold(a, i / n) if fold else 1.0
            p = V((cx + x * k, cy + y * k, cz))
            if bump:
                p += V(bump(p, a, i / n))
            line.append(p)
        P.append(line)
    tf = (lambda i, j: tint(j / seg * TAU, i / n)) if tint else None
    return grid(name, P, material, wrap=True, tint=tf, uv=uv, cap=cap)


def spline(rows, sub):
    """Catmull-Rom ara değerleri; satırlar sayı demetleri."""
    if sub <= 1:
        return [tuple(r) for r in rows]
    out = []
    n = len(rows)
    for i in range(n - 1):
        a, b, c, d = rows[max(0, i - 1)], rows[i], rows[i + 1], rows[min(n - 1, i + 2)]
        for k in range(sub):
            t = k / sub
            out.append(tuple(0.5 * (2 * q + (r - p) * t + (2 * p - 5 * q + 4 * r - s) * t * t + (3 * q - p - 3 * r + s) * t ** 3)
                             for p, q, r, s in zip(a, b, c, d)))
    out.append(tuple(rows[-1]))
    return out


def sweep(name, pts, radii, material, seg=8, sub=3, flat=1.0, up=(0, 0, 1), tint=None, uv=None, cap=(True, True), twist=0.0):
    """Yol boyunca kesintisiz tüp. flat: up yönündeki kalınlık oranı."""
    rows = spline([(*V(p), r) for p, r in zip(pts, radii)], sub)
    C = [V(r[:3]) for r in rows]
    P, n = [], len(C) - 1
    side = None
    for i, p in enumerate(C):
        d = (C[min(n, i + 1)] - C[max(0, i - 1)]).normalized()
        if side is None:
            side = d.cross(V(up))
            if side.length < 1e-3:
                side = d.cross(V((0, 1, 0)))
        side = (side - d * side.dot(d)).normalized()
        nrm = side.cross(d)
        r = max(rows[i][3], 0.0)
        tw = twist * i / n
        P.append([p + (side * math.cos(j / seg * TAU + tw) + nrm * math.sin(j / seg * TAU + tw) * flat) * r for j in range(seg)])
    tf = (lambda i, j: tint(i / n)) if tint else None
    return grid(name, P, material, wrap=True, tint=tf, uv=uv, cap=cap)


def orb(name, loc, r, material, seg=10, rings=7, rot=None, tint=None, bump=None):
    """Küre / elipsoid; r sayı ya da üçlü."""
    r = V((r, r, r)) if isinstance(r, (int, float)) else V(r)
    m = Matrix.Translation(V(loc)) @ (rot.to_4x4() if rot else Matrix.Identity(4))
    P = []
    for i in range(rings + 1):
        t = i / rings * math.pi
        line = []
        for j in range(seg):
            a = j / seg * TAU
            d = V((math.sin(a) * math.sin(t), -math.cos(a) * math.sin(t), math.cos(t)))
            k = bump(d) if bump else 1.0
            line.append(m @ V((d.x * r.x * k, d.y * r.y * k, d.z * r.z * k)))
        P.append(line)
    tf = (lambda i, j: tint(i / rings)) if tint else None
    return grid(name, P, material, wrap=True, tint=tf)


def box(name, loc, size, material, rot=None, taper=1.0):
    """Kutu; taper üst yüzün daralması."""
    m = Matrix.Translation(V(loc)) @ (rot.to_4x4() if rot else Matrix.Identity(4))
    sx, sy, sz = (V(size) / 2)
    P = [[m @ V((x * sx * k, y * sy * k, z)) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, k in ((-sz, 1.0), (sz, taper))]
    return grid(name, P, material, wrap=True, cap=(True, True))


def aim(d, up=(0, 0, 1)):
    """Yerel Z'yi d yönüne çeviren dönme (yerel Y olabildiğince up)."""
    z = V(d).normalized()
    y = V(up) - z * V(up).dot(z)
    y = y.normalized() if y.length > 1e-3 else z.orthogonal().normalized()
    x = y.cross(z)
    return Matrix((x, y, z)).transposed()


def lathe(name, profile, at, axis, material, seg=14, tint=None, cap=(False, False)):
    """(yarıçap, yükseklik) profilini at noktasında axis çevresinde döndürür."""
    m = aim(axis)
    P = [[V(at) + m @ V((math.cos(j / seg * TAU) * r, math.sin(j / seg * TAU) * r, h)) for j in range(seg)] for r, h in profile]
    return grid(name, P, material, wrap=True, tint=(lambda i, j: tint(i / (len(profile) - 1))) if tint else None, cap=cap)


def ring(name, at, r, thick, material, axis=(0, 0, 1), seg=18, arc=(0, 1), sides=5, wobble=None):
    """Halka ya da yay (arc 0..1)."""
    m = aim(axis)
    n = max(3, round(seg * (arc[1] - arc[0])))
    full = arc[1] - arc[0] >= 0.999
    P = []
    for i in range(n + 1):
        a = lerp(arc[0], arc[1], i / n) * TAU
        d = V((math.cos(a), math.sin(a), 0))
        k = wobble(i) if wobble else 1.0
        P.append([V(at) + m @ (d * (r + math.cos(b) * thick * k) + V((0, 0, math.sin(b) * thick * k)))
                  for b in (q / sides * TAU for q in range(sides))])
    return grid(name, P, material, wrap=True, cap=(not full, not full))


def fuse(name, parts, material, voxel=0.022, tris=1600, soft=4, tint=None):
    """Parçaları tek derili et hâline getirir: hacimce birleştir, yumuşat, sadeleştir."""
    ob = ps2.join(name, parts)
    for p in list(ob.data.uv_layers):
        ob.data.uv_layers.remove(p)
    ob.data.materials.clear()
    for kind, args in (("REMESH", dict(mode="VOXEL", voxel_size=voxel)), ("SMOOTH", dict(factor=0.5, iterations=soft)), ("DECIMATE", {})):
        md = ob.modifiers.new(kind, kind)
        for k, v in args.items():
            setattr(md, k, v)
        if kind == "DECIMATE":
            n = sum(len(p.vertices) - 2 for p in ob.data.polygons)
            md.ratio = min(1.0, tris / max(1, n))
        bpy.ops.object.select_all(action="DESELECT")
        bpy.context.view_layer.objects.active = ob
        ob.select_set(True)
        bpy.ops.object.modifier_apply(modifier=md.name)
    me = ob.data
    for a in [a for a in me.color_attributes]:
        me.color_attributes.remove(a)
    me.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
    for c in me.attributes["Col"].data:
        c.color = (1, 1, 1, 1)
    me.materials.append(material)
    for p in me.polygons:
        p.material_index = 0
    ps2.box_uv(ob, 1.7)
    return tinted(ob, tint) if tint else ob


# ---------------------------------------------------------------- yüz

class Face:
    """Tek örgü baş: c merkez, h yarı yükseklik. Çene ağız hizasından ayrılır."""

    def __init__(self, c, skin, w=0.105, d=0.125, h=0.155, jaw=0.3, brow=1.0, nose=1.0, cheek=1.0, chin=1.0,
                 gaunt=0.0, lips=(0.78, 0.5, 0.48), old=0.0):
        self.c, self.w, self.d, self.h = V(c), w, d, h
        self.k = dict(jaw=jaw, brow=brow, nose=nose, cheek=cheek, chin=chin, gaunt=gaunt, old=old)
        self.skin, self.lips = skin, lips

    def at(self, a, t, grow=0.0):
        """Açı a (0 önde), t 0 tepe .. 1 çene altı; grow deriden uzaklık."""
        k = self.k
        s, z = math.sin(t * math.pi), math.cos(t * math.pi)
        x, y = math.sin(a) * s, -math.cos(a) * s
        w = 1.0 - k["jaw"] * max(0.0, -z) ** 1.4 * (0.5 + 0.5 * (y < 0))
        p = V((x * (self.w + grow) * w, y * (self.d + grow) + (0.012 if y > 0 else 0.0), z * (self.h + grow)))
        if y < 0:
            u, v = p.x / self.w, p.z / self.h
            f = smoothstep(0.0, 0.5, -y)
            o = 0.0
            tip = smoothstep(0.34, -0.12, v) * smoothstep(-0.3, -0.18, v)
            o += 0.036 * k["nose"] * gauss(u, 0.17 + 0.07 * tip) * tip
            o += 0.013 * k["brow"] * gauss(v - 0.36, 0.13) * gauss(abs(u) - 0.33, 0.4)
            o -= 0.022 * gauss(abs(u) - 0.42, 0.21) * gauss(v - 0.16, 0.14)
            o += 0.010 * k["cheek"] * gauss(abs(u) - 0.58, 0.2) * gauss(v + 0.12, 0.17)
            o -= 0.020 * k["gaunt"] * gauss(abs(u) - 0.55, 0.2) * gauss(v + 0.45, 0.2)
            o += 0.010 * gauss(u, 0.28) * (gauss(v + 0.42, 0.06) + gauss(v + 0.56, 0.06))
            o -= 0.006 * gauss(u, 0.34) * gauss(v + 0.49, 0.035)
            o += 0.018 * k["chin"] * gauss(u, 0.26) * gauss(v + 0.82, 0.16)
            p.y -= o * f * (self.d / 0.125)
        return self.c + p

    def tint(self, a, t):
        z = math.cos(t * math.pi)
        x = math.sin(a) * math.sin(t * math.pi)
        if math.cos(a) <= 0:
            return (0.92, 0.9, 0.9)
        c = V((1, 1, 1))
        c *= 1 - 0.5 * gauss(abs(x) - 0.42, 0.2) * gauss(z - 0.16, 0.13)
        lip = gauss(x, 0.24) * (gauss(z + 0.42, 0.055) + gauss(z + 0.56, 0.055))
        c = c.lerp(V(self.lips), min(1, lip))
        c *= 1 - 0.55 * gauss(x, 0.3) * gauss(z + 0.49, 0.03)
        blush = gauss(abs(x) - 0.55, 0.2) * gauss(z + 0.15, 0.18) * 0.16
        c = V((c.x, c.y * (1 - blush), c.z * (1 - blush)))
        return tuple(c)

    # sütunlar önde sıkışır: burun ve göz için ayrıntı orada gerekir
    def _angles(self, seg):
        return [(s - 0.42 * math.sin(s)) for s in (j / seg * TAU - math.pi for j in range(seg))]

    def build(self, eye=None, iris=None, seg=26, rows=24, lid=None):
        """(baş parçaları, çene parçaları, menteşe)"""
        A = self._angles(seg)
        # satırlar yüz bandında sık
        T = [i / rows for i in range(rows + 1)]
        P = [[self.at(a, t) for a in A] for t in T]
        cut = self.c.z - 0.49 * self.h
        jawf = lambda i, j: (P[i][j].z + P[i + 1][j].z) / 2 < cut and abs(A[j]) < 1.75
        head = [grid("skull", P, self.skin, wrap=True, tint=lambda i, j: self.tint(A[j], T[i]), keep=lambda i, j: not jawf(i, j)),
                orb("mouthvoid", self.c + V((0, -self.d * 0.36, -0.42 * self.h)), (self.w * 0.62, self.d * 0.5, self.h * 0.3), dark(), 8, 5)]
        jaw = [grid("jaw", P, self.skin, wrap=True, tint=lambda i, j: self.tint(A[j], T[i]), keep=jawf)]
        for o in head[:1] + jaw:  # açık yüzeyin normalleri içe dönmesin
            if sum((p.normal.dot(p.center - self.c) for p in o.data.polygons)) < 0:
                o.data.flip_normals()
        for s in (-1, 1):
            e = self.eye(s)
            r = self.w * 0.225
            if eye:
                head.append(orb(f"eye{s}", e, (r, r * 0.55, r * 0.62), eye, 8, 6))
            if iris:
                head.append(orb(f"iris{s}", e + V((s * r * 0.10, -r * 0.36, 0)), (r * 0.50, r * 0.30, r * 0.54), iris, 7, 5))
            # üst kapak: bakışa ağırlık verir
            head.append(orb(f"lid{s}", e + V((0, 0.002, r * 0.30)), (r * 1.12, r * 0.62, r * (0.42 if lid is None else lid)), self.skin, 8, 5, tint=lambda t: (0.72, 0.62, 0.62)))
            # kulak
            head.append(orb(f"ear{s}", self.at(s * 1.62, 0.5) + V((s * 0.004, 0, 0)), (0.012, 0.024, 0.036), self.skin, 6, 5))
        return head, jaw, self.c + V((0, self.d * 0.15, -0.35 * self.h))

    def eye(self, s):
        return self.at(s * 0.45, 0.45) + V((0, 0.006, 0))

    def brows(self, material, slant=0.0, thick=0.011):
        out = []
        for s in (-1, 1):
            pts = [self.at(s * a, t, 0.004) for a, t in ((0.13, 0.405 + slant), (0.4, 0.375), (0.78, 0.4 - slant))]
            out.append(sweep(f"brow{s}", pts, [thick, thick, 0.003], material, seg=4, sub=2, flat=0.6))
        return out

    def cap(self, name, material, grow, line, seg=22, rows=11, tint=None, uv=(5, 1), rough=0.0):
        """Başı saran kabuk (saç, miğfer): line(açı) t sınırı."""
        A = self._angles(seg)
        P = [[self.at(a, line(a) * i / rows, grow * (1 + rough * math.sin(a * 9 + i * 1.3)) * (0.35 if i == rows else 1.0)) for a in A]
             for i in range(rows + 1)]
        return grid(name, P, material, wrap=True, uv=uv, tint=(lambda i, j: tint(i / rows)) if tint else None)


# ---------------------------------------------------------------- uzuvlar

def ik(a, b, l1, l2, pole):
    """a'dan b'ye iki kemik; dirsek pole yönüne kırılır."""
    a, b = V(a), V(b)
    d = b - a
    L = min(d.length, (l1 + l2) * 0.999)
    d.normalize()
    x = (l1 * l1 - l2 * l2 + L * L) / (2 * L)
    h = math.sqrt(max(0.0, l1 * l1 - x * x))
    p = V(pole) - d * V(pole).dot(d)
    return a + d * x + p.normalized() * h


def fist(name, at, grip, back, skin, r=0.03, size=1.0, claw=None):
    """Sapı kavrayan yumruk: grip sap yönü, back bileğe doğru."""
    at, g, b = V(at), V(grip).normalized(), V(back)
    b = (b - g * b.dot(g)).normalized()
    n = g.cross(b)
    k = size
    out = [orb(f"{name}palm", at + b * (r + 0.012 * k), (0.03 * k, 0.027 * k, 0.046 * k), skin, 8, 6, rot=aim(g, b))]
    R = r + 0.012 * k
    for f in range(4):
        c = at + g * (f - 1.5) * 0.021 * k
        pts = [c + (b * math.cos(a) + n * math.sin(a)) * R for a in (0.5, 1.4, 2.4, 3.5, 4.3)]
        out.append(sweep(f"{name}f{f}", pts, [0.012 * k, 0.0125 * k, 0.012 * k, 0.011 * k, 0.008 * k], skin, seg=5, sub=1))
    pts = [at + g * 0.03 * k + (b * math.cos(a) + n * math.sin(a)) * R * 1.08 for a in (-0.3, -1.2, -2.2)]
    out.append(sweep(f"{name}th", pts, [0.014 * k, 0.013 * k, 0.008 * k], skin, seg=5, sub=1))
    return out


def hand(name, at, d, palm, skin, claw=None, size=1.0, spread=0.9, curl=0.35, n=4, nail=0.05):
    """Açık el / pençe: d parmak yönü, palm avuç normali."""
    at, d, p = V(at), V(d).normalized(), V(palm)
    p = (p - d * p.dot(d)).normalized()
    side = d.cross(p)
    k = size
    out = [orb(f"{name}palm", at, (0.042 * k, 0.02 * k, 0.05 * k), skin, 8, 6, rot=aim(d, p))]
    for f in range(n + 1):
        thumb = f == n
        t = (f / (n - 1) - 0.5) if not thumb else -1.0
        a = at + side * t * 0.06 * k + d * (0.035 if not thumb else -0.01) * k
        fd = (d + side * t * spread * (1.0 if not thumb else 0.8)).normalized()
        L = (0.085 - 0.03 * t * t) * k
        q = [a, a + fd * L * 0.55 + p * L * curl * 0.15, a + fd * L * 0.95 + p * L * curl * 0.75]
        out.append(sweep(f"{name}g{f}", q, [0.014 * k, 0.012 * k, 0.009 * k], skin, seg=5, sub=2))
        if claw:
            tip = q[2] + (fd + p * (curl + 0.35)).normalized() * nail * k
            out.append(sweep(f"{name}n{f}", [q[2] - fd * 0.008 * k, q[2] + fd * nail * 0.5 * k + p * 0.006 * k, tip],
                             [0.010 * k, 0.007 * k, 0.0], claw, seg=4, sub=1))
    return out


def blade(name, a, b, w, material, thick=0.22, tip=0.12, up=(0, 1, 0), waist=0.0):
    """Yassı elmas kesitli namlu, uca doğru sivrilir. up: geniş yüzün normali."""
    a, b = V(a), V(b)
    pts = [a.lerp(b, t) for t in (0, 0.3, 0.65, 1 - tip, 1)]
    return sweep(name, pts, [w, w * (1 - waist), w * 0.96, w * 0.82, 0.0], material, seg=4, sub=1, flat=thick, up=up, cap=(True, False))


def flames(name, a, b, material, w=0.05, n=6, wild=1.0, seed=1):
    """Namlunun çevresinde yalayan alev dilleri."""
    rng = np.random.default_rng(seed)
    a, b = V(a), V(b)
    d = (b - a).normalized()
    s = d.cross(V((0, 1, 0))).normalized()
    L = (b - a).length
    out = [sweep(name, [a, a.lerp(b, 0.35) + s * w * 0.25, a.lerp(b, 0.7) - s * w * 0.3, b + d * 0.06 * wild], [w * 0.8, w, w * 0.65, 0.0],
                 material, seg=6, sub=3, flat=0.4, up=(0, 1, 0), uv=(1, 0.95))]
    for k in range(n):
        t = 0.05 + 0.75 * k / max(1, n - 1)
        sg = 1 if k % 2 else -1
        r = L * (0.16 + 0.1 * rng.random()) * wild
        p = a.lerp(b, t) + s * sg * w * 0.5
        y = V((0, (rng.random() - 0.5) * 0.05, 0))
        out.append(sweep(f"{name}t{k}", [p, p + s * sg * w * 0.9 + d * r * 0.4 + y, p + s * sg * w * 0.75 + d * r * 1.1 + y * 2],
                         [w * 0.42, w * 0.34, 0.0], material, seg=4, sub=2, flat=0.5, up=(0, 1, 0), uv=(1, 0.95)))
    return out


# ---------------------------------------------------------------- kanatlar

def feather(name, a, d, L, w, nrm, material, c0=(1, 1, 1), c1=(1, 1, 1), bend=0.08, cut=0.0):
    """Tek tüy: üç şeritli yaprak, sapı hafif kabarık. c0 kök, c1 uç rengi."""
    a, d, nrm = V(a), V(d).normalized(), V(nrm).normalized()
    s = d.cross(nrm).normalized()
    rows = []
    prof = ((0.0, 0.35), (0.25, 0.9), (0.6, 1.0), (0.86, 0.75), (1.0, 0.0))
    for t, k in prof:
        p = a + d * L * t - nrm * bend * L * t * t
        q = k * w * 0.5 * (1 - cut * (t > 0.5))
        rows.append([p - s * q, p + nrm * w * 0.12 * k, p + s * q])
    tint = lambda i, j: tuple(lerp(x, y, smoothstep(0.3, 1.0, prof[i][0])) * (1.0 if j == 1 else 0.93) for x, y in zip(c0, c1))
    return grid(name, rows, material, tint=tint, uv=(1, 0.97))


def feather_wing(s, root, material, cover, span=1.0, lift=0.62, sweepb=0.34, fold=0.0, ragged=0, seed=1, bone=None, count=10,
                 length=1.0):
    """Tüylü kanat: omuz, dirsek ve bilek kemiği; el ucundan yelpaze açan
    telekler, kol boyunca ikinciller, üstte iki sıra örtü tüyü.
    lift bilek yüksekliği, fold 0 açık .. 1 toplanmış, ragged eksik tüy sayısı.
    Kök-uç renk geçişi dokudadır (material telekler, cover örtü tüyleri)."""
    rng = np.random.default_rng(seed)
    root = V(root)
    wx = 1.0 - 0.45 * fold

    def at(x, z, lay=0.0):
        return root + V((s * x * span * wx, 0.05 + sweepb * abs(x) * span + lay, z * span))

    joints = [(0.0, 0.0), (0.27, lift * 0.52), (0.60, lift), (0.86, lift * 0.94)]
    B = [at(x, z) for x, z in joints]
    bm = bone or cover
    out = [sweep(f"wingbone{s}", B, [0.05 * span, 0.058 * span, 0.05 * span, 0.016 * span], bm, seg=6, sub=3)]
    nrm = V((s * -sweepb, 1.0, 0.0)).normalized()  # arkaya bakan yüz
    curve = spline([tuple(b) for b in B], 8)

    def along(t):
        f = t * (len(curve) - 1)
        i = min(int(f), len(curve) - 2)
        return V(curve[i]).lerp(V(curve[i + 1]), f - i)

    def direction(deg):
        a = math.radians(deg)
        x = math.cos(a)
        return V((s * x, sweepb * x, math.sin(a)))

    gone = set(rng.choice(count * 2, size=ragged, replace=False).tolist()) if ragged else set()
    # telekler: bilekten uca; ikinciller: dirsekten bileğe
    spread_hi = 14 - 62 * fold
    for k in range(count):
        t = k / (count - 1)
        p = along(lerp(0.62, 0.985, t))
        deg = lerp(-84, spread_hi, t ** 1.25)
        L = lerp(0.80, 0.66, t) * (1 + 0.24 * math.sin(t * math.pi)) * span * length
        if k in gone:
            L *= 0.35 + 0.2 * rng.random()
        out.append(feather(f"wingp{s}{k}", p + nrm * (0.012 + 0.004 * k), direction(deg + rng.normal() * 1.5), L, 0.135 * span, nrm,
                           material, cut=0.3 if ragged else 0.0))
    for k in range(count):
        t = k / (count - 1)
        p = along(lerp(0.07, 0.6, t))
        deg = lerp(-104, -85, t)
        L = lerp(0.46, 0.80, t) * span * length
        if k + count in gone:
            L *= 0.4
        out.append(feather(f"wings{s}{k}", p + nrm * 0.010, direction(deg + rng.normal() * 1.5), L, 0.125 * span, nrm, material))
    for row, (m, L0, lay, w) in enumerate(((13, 0.36, -0.012, 0.10), (13, 0.19, -0.034, 0.085))):
        for k in range(m):
            t = k / (m - 1)
            p = along(lerp(0.05, 0.97, t))
            deg = lerp(-100, -80, min(1, t * 1.4)) if t < 0.65 else lerp(-80, spread_hi - 8, (t - 0.65) / 0.35)
            out.append(feather(f"wingc{s}{row}{k}", p + nrm * lay, direction(deg), L0 * span * (0.85 + 0.3 * math.sin(t * math.pi)), w * span, nrm, cover))
    return out


def bat_wing(s, root, bone, skin, span=1.0, lift=0.7, sweepb=0.35, fingers=4, claw=None, tatter=0.0, seed=1, tone=(1, 1, 1)):
    """Zar kanat: parmak kemikleri arasında gerilen, kenarı oyuk zar."""
    rng = np.random.default_rng(seed)
    root = V(root)

    def at(x, z, b=0.0):
        return root + V((s * x * span, 0.05 + sweepb * abs(x) * span + b, z * span))

    wrist = at(0.55, lift)
    out = [sweep(f"wingbone{s}", [root, at(0.26, lift * 0.42, 0.03), wrist], [0.055 * span, 0.045 * span, 0.036 * span], bone, seg=6, sub=3)]
    tips = []
    for k in range(fingers):
        t = k / (fingers - 1)
        a = math.radians(lerp(22, -98, t))
        L = lerp(0.86, 0.92, math.sin(t * math.pi)) * (1 - 0.12 * t)
        tips.append((0.55 + math.cos(a) * L, lift + math.sin(a) * L))
    edges = []
    for k, (x, z) in enumerate(tips):
        mid = at(lerp(0.55, x, 0.5) + 0.03, lerp(lift, z, 0.5) + 0.05, 0.05)
        tip = at(x, z)
        pts = [wrist, mid, tip]
        out.append(sweep(f"wingf{s}{k}", pts, [0.028 * span, 0.018 * span, 0.0], bone, seg=5, sub=3))
        edges.append([V(p) for p in spline([tuple(q) for q in pts], 3)])
    body = [V(p) for p in spline([tuple(wrist), tuple(at(0.26, lift * 0.42, 0.03)), tuple(root + V((0, 0.02, -0.45 * span)))], 3)]
    edges.append(body)
    n = len(edges[0])
    for k in range(len(edges) - 1):
        A, B = edges[k], edges[k + 1]
        cols = 5
        P = []
        for i in range(n):
            line = []
            for j in range(cols):
                t = j / (cols - 1)
                p = A[i].lerp(B[i], t)
                bow = math.sin(t * math.pi)
                p = p.lerp(wrist, 0.24 * bow * (i / (n - 1)) ** 2 + (tatter * rng.random() if 0 < j < cols - 1 and i == n - 1 else 0))
                p.y += 0.07 * span * bow * (i / (n - 1))
                line.append(p)
            P.append(line)
        out.append(grid(f"wingm{s}{k}", P, skin, tint=lambda i, j: tuple(c * lerp(0.62, 1.12, i / (n - 1)) for c in tone)))
    if claw:
        out.append(sweep(f"wingk{s}", [wrist, wrist + V((s * 0.02, -0.02, 0.09)) * span, wrist + V((s * 0.09, -0.03, 0.15)) * span],
                         [0.03 * span, 0.02 * span, 0.0], claw, seg=5, sub=2))
    return out


# ---------------------------------------------------------------- birleştirme

class Figure:
    """Parça grupları; finish() gölgeyi pişirir, eklemleri kurar, GLB yazar."""

    JOINTS = ("Head", "Jaw", "ArmL", "ArmR", "WingL", "WingR")

    def __init__(self, key):
        lib.reset()
        self.key = key
        self.root = lib.empty(key)
        self.parts = {g: [] for g in ("Body",) + self.JOINTS}
        self.pivot = {}

    def add(self, group, *obs):
        for o in obs:
            self.parts[group] += o if isinstance(o, (list, tuple)) else [o]
        return self

    def arm(self, s, *obs):
        return self.add("ArmL" if s < 0 else "ArmR", *obs)

    def wing(self, s, *obs):
        return self.add("WingL" if s < 0 else "WingR", *obs)

    def all(self):
        return [o for g in self.parts.values() for o in g]

    def transform(self, m, groups=None):
        for g in groups or self.parts:
            for o in self.parts[g]:
                moved(o, m)
            if g in self.pivot:
                self.pivot[g] = m @ self.pivot[g]
        return self

    def bend(self, k, z0=1.0):
        """Kamburluk: z0 üstü öne ve hafif aşağı eğilir (eklemlerle birlikte)."""
        def g(p):
            h = max(0.0, p.z - z0)
            return V((p.x, p.y - k * h * h, p.z - 0.35 * k * h * h))
        for o in self.all():
            for v in o.data.vertices:
                v.co = g(v.co)
            o.data.update()
        self.pivot = {n: g(p) for n, p in self.pivot.items()}
        return self

    def bake(self, rays=20, reach=0.45, floor=0.58):
        """Köşe başına kapalılık: BVH'ye yarım küre ışınları."""
        vs, fs = [], []
        for o in self.all():
            k = len(vs)
            vs += [v.co.copy() for v in o.data.vertices]
            fs += [tuple(i + k for i in p.vertices) for p in o.data.polygons]
        tree = BVHTree.FromPolygons(vs, fs)
        dirs = []
        for i in range(rays):  # kosinüs ağırlıklı
            r, a = math.sqrt((i + 0.5) / rays), i * 2.39996
            dirs.append((r * math.cos(a), r * math.sin(a), math.sqrt(1 - r * r)))
        for g, obs in self.parts.items():
            soft = 0.45 if g.startswith("Wing") else 1.0
            for o in obs:
                m = o.data.materials[0]
                if m.name.startswith(("glow", "void", "flame")):
                    continue
                for v, c in zip(o.data.vertices, o.data.attributes["Col"].data):
                    f = aim(v.normal)
                    p = v.co + v.normal * 0.006
                    hit = 0.0
                    for d in dirs:
                        q = tree.ray_cast(p, f @ V(d), reach)[3]
                        if q is not None:
                            hit += 1 - q / reach
                    k = lerp(1.0, floor, min(1.0, hit / rays * 1.35) * soft)
                    # alttan üste hafif ışık geçişi: kalabalık tahtada okunurluk
                    k *= lerp(0.90, 1.0, smoothstep(0.0, 1.7, v.co.z))
                    c.color = (c.color[0] * k, c.color[1] * k * (0.985 + 0.015 * k), c.color[2] * k, 1.0)

    def finish(self, sharp=48):
        self.bake()
        nodes = {}
        for g in ("Body",) + self.JOINTS:
            obs = self.parts[g]
            if not obs:
                continue
            ob = ps2.join("Body" if g == "Body" else f"{g}Mesh", obs)
            me = ob.data
            for p in me.polygons:
                p.use_smooth = True
            me.set_sharp_from_angle(angle=math.radians(sharp))
            me.color_attributes.active_color_index = me.color_attributes.find("Col")
            me.color_attributes.render_color_index = me.color_attributes.find("Col")
            if g == "Body":
                ob.parent = self.root
                continue
            pv = ps2.pivot(g, self.pivot[g], self.root)
            if g == "Jaw":
                ps2.parent_keep(pv, nodes["Head"])
            nodes[g] = pv
            ps2.parent_keep(ob, pv)
        print(self.key, "üçgen:", ps2.tri_count(self.root))
        export(os.path.join(lib.MODELS, f"{self.key}.glb"), self.root)


def export(path, root):
    bpy.ops.object.select_all(action="DESELECT")
    for o in [root] + list(root.children_recursive):
        o.select_set(True)
    bpy.context.view_layer.objects.active = root
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", use_selection=True, export_apply=True, export_yup=True,
                              export_vertex_color="ACTIVE", export_all_vertex_colors=False, export_animations=False)


def show_vertex_colors():
    """İçe alınan GLB'lerde köşe rengini dokuyla çarpar (portre ve fragman);
    Blender'ın içe aktarıcısı COLOR_0'ı malzemeye bağlamaz."""
    for ob in bpy.data.objects:
        if ob.type != "MESH" or not ob.data.color_attributes:
            continue
        layer = ob.data.color_attributes[0].name
        for m in ob.data.materials:
            if m is None or m.get("vcol"):
                continue
            m["vcol"] = True
            nt = m.node_tree
            bsdf = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if bsdf is None:
                continue
            base = bsdf.inputs["Base Color"]
            vc = nt.nodes.new("ShaderNodeVertexColor")
            vc.layer_name = layer
            mx = nt.nodes.new("ShaderNodeVectorMath")
            mx.operation = "MULTIPLY"
            if base.links:
                nt.links.new(base.links[0].from_socket, mx.inputs[0])
            else:
                mx.inputs[0].default_value = base.default_value[:3]
            nt.links.new(vc.outputs["Color"], mx.inputs[1])
            nt.links.new(mx.outputs[0], base)


def run(builders):
    """EW_ONLY=ad[,ad] yalnız o modelleri kurar."""
    only = [k for k in os.environ.get("EW_ONLY", "").split(",") if k]
    for key, build in builders.items():
        if not only or key in only:
            build(key)
