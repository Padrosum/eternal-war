"""Göksel Ordu ve başmelekler. Kesintisiz gövde, yüz ve tüy tüy kanat
`sculpt.py` kitinden; burada insan biçimli figürün giysi, zırh, saç, hale ve
silah parçaları ile her birliğin tarifi var. Cehennem efendileri (lords.py)
ve İkinci Çağ insanları (age.py) aynı figürü kullanır.

Ayakları orijinde, yüzleri -Y'ye dönük, boyları ≈2 m.
"""

import math
import os
import sys

from mathutils import Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sculpt as S  # noqa: E402
from sculpt import TAU, gauss, lerp, smoothstep  # noqa: E402

V = Vector


# ---------------------------------------------------------------- gövde

TORSO = [(0, 0.005, 0.90, 0.178, 0.135), (0, 0.005, 1.00, 0.182, 0.138), (0, 0.0, 1.12, 0.150, 0.115), (0, 0.0, 1.25, 0.172, 0.128),
         (0, 0.0, 1.40, 0.214, 0.150), (0, 0.005, 1.50, 0.226, 0.142), (0, 0.01, 1.575, 0.165, 0.105), (0, 0.01, 1.62, 0.075, 0.072)]


def torso(o, material, grow=0.0, lo=0.0, hi=9.0, muscle=0.0, name="torso", seg=20):
    """Gövde kabuğu; muscle göğüs ve karın kabartısı, fat göbek."""
    fat, broad = o.get("fat", 0.0), o.get("broad", 1.0)
    rows = [(x, y - 0.06 * fat * gauss(z - 1.08, 0.2), z, rx * (broad if z > 1.2 else 1) + grow + 0.15 * fat * gauss(z - 1.08, 0.28),
             ry + grow + 0.17 * fat * gauss(z - 1.08, 0.26), 2.3) for x, y, z, rx, ry in TORSO if lo <= z <= hi]

    def bump(p, a, t):
        if not muscle or math.cos(a) < 0:
            return (0, 0, 0)
        d = 0.040 * gauss(abs(p.x) - 0.092, 0.080) * gauss(p.z - 1.430, 0.062)
        d -= 0.022 * gauss(p.x, 0.022) * smoothstep(1.02, 1.2, p.z)
        for z in (1.31, 1.235, 1.16):
            d += 0.024 * gauss(abs(p.x) - 0.048, 0.030) * gauss(p.z - z, 0.026)
        return (0, -d * muscle, 0)

    return S.loft(name, rows, material, seg=seg, sub=4 if muscle else 2, bump=bump)


def robe(o, m, trim, top=1.10, hem=0.05, flare=1.0, folds=9, slit=False, ragged=0.0):
    """Kıvrımlı uzun etek ve işlemeli etek ucu."""
    fat = o.get("fat", 0.0)

    def rad(t):
        return lerp(0.165, 0.37, t ** 0.85) * lerp(1, flare, t) + 0.13 * fat * (1 - t) ** 2

    def fold(a, t):
        return 1 + 0.10 * t * math.cos(folds * a + 1.2 * math.sin(a * 2)) + 0.035 * t * math.cos(folds * 2.3 * a + 1)

    rows = [(0, 0.035 * t, lerp(top, hem, t), rad(t), rad(t) * lerp(0.80, 0.94, t)) for t in (0, 0.12, 0.3, 0.55, 0.8, 1)]
    seg = 40
    drop = (lambda p, a, t: (0, 0, (t > 0.99) * ragged * (0.5 + 0.5 * math.sin(a * 13) * math.sin(a * 5 + 1)))) if ragged else None
    shade = lambda a, t: (lambda k: (k, k, k))(1 - 0.28 * t * (0.5 - 0.5 * math.cos(folds * a + 1.2 * math.sin(a * 2))))
    out = [S.loft("robe", rows, m, seg=seg, fold=fold, cap=(True, False), sub=2, tint=shade, bump=drop)]
    if trim and not ragged:
        def band(t0, t1, g):
            r = [(0, 0.035 * t, lerp(top, hem, t), rad(t) + g, rad(t) * lerp(0.80, 0.94, t) + g) for t in (t0, (t0 + t1) / 2, t1)]
            return S.loft("hem", r, trim, seg=seg, fold=lambda a, t: fold(a, lerp(t0, t1, t)), cap=(False, False))
        out += [band(0.93, 1.0, 0.008), band(0.875, 0.895, 0.006)]
    return out


def legs(o, skin, armor, trim, boots, bare=False):
    """Ayrık duruşlu bacaklar, dizlik ve baldırlık."""
    out = []
    for s, fy in ((-1, -0.05), (1, 0.04)):
        hip, knee, ank = V((s * 0.095, 0.0, 0.95)), V((s * 0.135, fy - 0.035, 0.52)), V((s * 0.15, fy + 0.02, 0.09))
        calf = knee.lerp(ank, 0.35) + V((0, 0.02, 0))
        out.append(S.sweep(f"leg{s}", [hip, hip.lerp(knee, 0.45), knee, calf, ank, ank + V((0, 0.012, -0.05))], [0.098, 0.090, 0.058, 0.064, 0.042, 0.040], skin, seg=10, sub=2))
        f = ank + V((s * 0.012, -0.03, -0.055))
        out.append(S.sweep(f"foot{s}", [ank + V((0, 0.045, -0.045)), f, f + V((s * 0.015, -0.12, -0.008))], [0.038, 0.046, 0.030], boots, seg=8, sub=2, flat=0.72))
        if not bare:
            out.append(S.sweep(f"greave{s}", [knee + V((0, -0.006, 0.05)), knee + V((0, -0.010, 0)), calf + V((0, -0.006, 0)), ank + V((0, 0, 0.02))],
                               [0.052, 0.072, 0.074, 0.054], armor, seg=10, sub=2))
            out.append(S.orb(f"kneecap{s}", knee + V((0, -0.048, 0.008)), (0.042, 0.032, 0.052), trim, 8, 5))
            out.append(S.sweep(f"sabaton{s}", [ank + V((0, 0, 0.03)), f + V((0, 0.01, 0.012)), f + V((s * 0.013, -0.09, 0.006))], [0.046, 0.050, 0.030], armor, seg=8, sub=2, flat=0.75))
    return out


def pteruges(material, trim, z=1.04, L=0.34, n=16, r=0.195, flare=0.5):
    """Asker eteği: bel çevresinde deri şeritler."""
    out = []
    for row, (l, g) in enumerate(((L, 0.0), (L * 0.55, 0.018))):
        for k in range(n):
            a = (k + row * 0.5) / n * TAU
            d = V((math.sin(a), -math.cos(a) * 0.82, 0))
            top = d * (r + g) + V((0, 0, z))
            end = top + d * l * flare * 0.55 + V((0, 0, -l))
            t = V((math.cos(a), math.sin(a) * 0.82, 0)) * (0.6 * r * TAU / n)
            nrm = d * 0.006
            P = [[p - t * w, p + nrm * 2, p + t * w] for p, w in ((top, 0.9), (top.lerp(end, 0.8), 1.0), (end, 0.5))]
            out.append(S.grid(f"strip{row}{k}", P, material, tint=lambda i, j, q=0.86 + 0.14 * (k % 2): (q, q, q)))
            out.append(S.orb(f"stud{row}{k}", top.lerp(end, 0.8) + d * 0.012, 0.012, trim, 5, 4))
    return out


def belt(o, trim, gem, z=1.07):
    k = 0.15 * o.get("fat", 0.0)
    y = -0.06 * o.get("fat", 0.0)
    rx, ry = 0.168 + k, 0.132 + k * 1.1
    return [S.loft("belt", [(0, y, z - 0.028, rx + 0.004, ry + 0.004), (0, y, z - 0.02, rx + 0.02, ry + 0.02), (0, y, z + 0.02, rx + 0.02, ry + 0.02), (0, y, z + 0.028, rx + 0.004, ry + 0.004)],
                   trim, seg=20, cap=(False, False)),
            S.lathe("buckle", [(0.0, 0.022), (0.034, 0.018), (0.046, 0.0)], (0, y - ry - 0.014, z), (0, -1, 0), trim, seg=10),
            S.orb("gem", (0, y - ry - 0.036, z), (0.022, 0.012, 0.022), gem, 8, 5)]


def cape(material, w=1.15, hem=0.08, flare=1.0, folds=5, trim=None, ragged=0.0, top=1.585):
    """Omuzlardan dökülen, kıvrımlı pelerin."""
    rows, cols = 9, 21

    def at(i, j, g=0.0):
        t, u = i / (rows - 1), j / (cols - 1) * 2 - 1
        a = math.pi + u * w * lerp(1.05, 0.95, t)
        f = 1 + 0.10 * t * math.cos(u * folds * math.pi) * flare
        rx, ry = lerp(0.215, 0.47 * flare, t ** 0.9) * f + g, lerp(0.125, 0.44 * flare, t ** 0.8) * f + g
        z = lerp(top, hem, t) + (ragged * (0.5 + 0.5 * math.sin(j * 2.4) * math.cos(j * 1.1)) if i == rows - 1 else 0)
        return V((math.sin(a) * rx, -math.cos(a) * ry + 0.02, z))

    P = [[at(i, j) for j in range(cols)] for i in range(rows)]
    shade = lambda i, j: (lambda k: (k, k, k))(1 - 0.3 * (i / (rows - 1)) * (0.5 - 0.5 * math.cos((j / (cols - 1) * 2 - 1) * folds * math.pi)))
    out = [S.grid("cape", P, material, tint=shade)]
    if trim:
        n = rows - 1
        out.append(S.grid("capehem", [[at(n, j, 0.004) + V((0, 0, z)) for j in range(cols)] for z in (0.075, 0.035, -0.004)], trim))
    return out


def tabard(material, trim, z0=1.05, z1=0.36, w=0.10, y=-0.155, sag=0.11):
    P, B = [], []
    for i in range(7):
        t = i / 6
        ww = w * lerp(0.8, 1.15, t)
        zz = lerp(z0, z1, t)
        yy = y - sag * t - 0.012 * math.sin(t * 6)
        P.append([V((x * ww, yy - 0.012 * (1 - abs(x)), zz - (0.05 * (1 - abs(x)) if i == 6 else 0))) for x in (-1, -0.5, 0, 0.5, 1)])
    for x in (-1, 1):
        B.append(S.sweep(f"tabedge{x}", [r[0 if x < 0 else -1] for r in P[::2]], [0.009] * 4, trim, seg=4, sub=1))
    return [S.grid("tabard", P, material)] + B


def pauldron(s, armor, trim, size=1.0, layers=3, spikes=0, at=None):
    """Katlı omuzluk: kubbe ve altına inen bantlar."""
    c = V(at or (s * 0.245, 0.0, 1.535))
    ax = V((s * 0.62, -0.05, 0.8))
    k = size
    out = [S.lathe(f"paul{s}", [(0.0, 0.098 * k), (0.045 * k, 0.090 * k), (0.082 * k, 0.062 * k), (0.104 * k, 0.018 * k), (0.108 * k, -0.02 * k)], c, ax, armor, seg=14),
           S.ring(f"paulrim{s}", c + ax.normalized() * -0.018 * k, 0.108 * k, 0.010 * k, trim, ax, seg=14)]
    for q in range(1, layers):
        a2 = V((s * (0.62 + 0.38 * q), -0.05, 0.8 - 0.42 * q))
        cc = c + V((s * 0.030 * q, 0, -0.042 * q)) * k
        out.append(S.lathe(f"paul{s}{q}", [(0.070 * k, 0.055 * k), (0.092 * k, 0.018 * k), (0.096 * k, -0.018 * k)], cc, a2, armor, seg=12))
    for q in range(spikes):
        t = (q / max(1, spikes - 1) - 0.5) if spikes > 1 else 0
        b = c + ax.normalized() * 0.075 * k + V((s * 0.02, t * 0.11, 0)) * k
        out.append(S.sweep(f"paulsp{s}{q}", [b, b + V((s * 0.05, t * 0.04, 0.07)) * k, b + V((s * 0.065, t * 0.07, 0.165)) * k], [0.024 * k, 0.017 * k, 0], trim, seg=5, sub=2))
    return out


def arm(s, grip, skin, sleeve=None, plate=None, trim=None, axis=(0, 0, 1), broad=1.0, thick=1.0, open_hand=None, claw=None, pole=None, wide=0.0):
    """Omuzdan ele tek kol. axis sap yönü (yumruk) ya da open_hand = (parmak yönü, avuç).
    Döndürür: parçalar."""
    sh = V((s * 0.235 * broad, 0.0, 1.525))
    g = V(grip)
    back = (V((s * 0.33, 0.12, 1.24)) - g).normalized()
    if open_hand:
        back = -V(open_hand[0]).normalized()
    wrist = g + back * 0.062
    el = S.ik(sh, wrist, 0.295, 0.265, pole or (s * 0.75, 0.6, -0.5))
    k = thick
    out = [S.sweep(f"arm{s}", [sh, sh.lerp(el, 0.45), el, el.lerp(wrist, 0.35), wrist, wrist - back * 0.03],
                   [0.074 * k, 0.070 * k, 0.050 * k, 0.056 * k, 0.034 * k, 0.030 * k], skin, seg=9, sub=2)]
    if sleeve and wide:
        out.append(S.sweep(f"sleeve{s}", [sh, sh.lerp(el, 0.6), el, el.lerp(wrist, 0.55) + V((0, 0, -0.035 * wide)), el.lerp(wrist, 0.86) + V((0, 0, -0.075 * wide))],
                           [0.088 * k, 0.086 * k, 0.082, 0.082 + 0.028 * wide, 0.082 + 0.066 * wide], sleeve, seg=12, sub=2, cap=(True, False)))
    elif sleeve:
        out.append(S.sweep(f"sleeve{s}", [sh, sh.lerp(el, 0.5), el, el.lerp(wrist, 0.3)], [0.088 * k, 0.086 * k, 0.070 * k, 0.066 * k], sleeve, seg=10, sub=2))
    if plate:
        a, b = el.lerp(wrist, 0.18), el.lerp(wrist, 0.95)
        out.append(S.sweep(f"brace{s}", [a, a.lerp(b, 0.5), b], [0.074 * k, 0.062 * k, 0.047 * k], plate, seg=10, sub=2))
        for q, r in ((a, 0.075), (b, 0.048)):
            out.append(S.ring(f"bracerim{s}{r}", q, r * k, 0.008, trim or plate, b - a, seg=10, sides=4))
    if open_hand:
        out += S.hand(f"hand{s}", g, open_hand[0], open_hand[1], skin, claw)
    else:
        out += S.fist(f"hand{s}", g, axis, back, skin)
    return out


# ---------------------------------------------------------------- baş

def hair_long(face, m, L=0.45, n=15, wave=0.03, part=0.0, front=True, thick=0.036):
    """Saç kabuğu ve omuzdan aşağı dalgalanan lüleler."""
    line = lambda a: lerp(0.30, 0.66, smoothstep(0.75, 1.5, abs(a)))
    out = [face.cap("hair", m, 0.020, line, rough=0.25)]
    for k in range(n):
        u = k / (n - 1) * 2 - 1
        a = math.pi + u * 1.95
        a0 = (a + math.pi) % TAU - math.pi
        p0, p1 = face.at(a0, 0.30, 0.012), face.at(a0, 0.62, 0.022)
        d = V((math.sin(a0), -math.cos(a0), 0))
        l = L * (1 - 0.25 * abs(u) * (k % 2))
        w = wave * (1 if k % 2 else -1)
        back = V((d.x * 0.05, 0.05, 0))
        q = [p0, p1, p1 + back * 0.8 + V((w, 0, -l * 0.35)), p1 + back * 1.3 + V((-w, 0, -l * 0.7)), p1 + back * 1.2 + V((w * 0.6, 0, -l))]
        out.append(S.sweep(f"lock{k}", q, [thick * 0.7, thick, thick * 0.95, thick * 0.7, 0.0], m, seg=5, sub=2, uv=(2, 1), up=d,
                           flat=0.7, tint=lambda t, c=0.86 + 0.14 * (k % 3) / 2: (c, c, c)))
    if front:  # yüzü çerçeveleyen iki tutam
        for s in (-1, 1):
            q = [face.at(s * 0.12, 0.17, 0.018), face.at(s * 0.75, 0.31, 0.018), face.at(s * 1.18, 0.5, 0.016), face.at(s * 1.25, 0.72, 0.02), face.at(s * 1.1, 0.9, 0.03)]
            out.append(S.sweep(f"fringe{s}", q, [0.018, 0.030, 0.026, 0.020, 0.0], m, seg=5, sub=2, uv=(2, 1)))
    return out


def hair_short(face, m, n=26, size=0.030, seed=3):
    """Klasik heykel gibi kısa bukleler."""
    line = lambda a: lerp(0.29, 0.60, smoothstep(0.8, 1.5, abs(a)))
    out = [face.cap("hair", m, 0.014, line, rough=0.3)]
    for k in range(n):
        t = 0.05 + 0.5 * ((k * 0.618) % 1.0)
        a = (k * 2.399) % TAU - math.pi
        if t > line(a) - 0.02:
            t = line(a) - 0.03
        p = face.at(a, t, 0.012)
        d = (p - face.c).normalized()
        s = d.cross(V((0, 0, 1))).normalized() if abs(d.z) < 0.95 else V((1, 0, 0))
        e = d.cross(s)
        q = [p, p + d * size * 0.7 + s * size * 0.6, p + d * size * 0.9 + e * size * 0.8, p + d * size * 0.3 + e * size * 1.3 - s * size * 0.4]
        out.append(S.sweep(f"curl{k}", q, [size * 0.75, size * 0.7, size * 0.55, 0.0], m, seg=5, sub=1, uv=(2, 1)))
    return out


def beard(face, m, L=0.16, n=9, wide=1.0, moustache=True):
    """Çeneye bağlı sakal (Jaw grubuna)."""
    out = []
    for k in range(n):
        u = k / (n - 1) * 2 - 1
        p = face.at(u * 0.95 * wide, 0.76 - 0.10 * abs(u), 0.004)
        l = L * (1 - 0.55 * u * u)
        out.append(S.sweep(f"beard{k}", [p + V((0, 0.012, 0.012)), p + V((u * 0.012, -0.012, -l * 0.5)), p + V((-u * 0.02, 0.0, -l))],
                           [0.020, 0.024, 0.0], m, seg=5, sub=2, uv=(2, 1)))
    return out


def moustache(face, m, L=0.06):
    return [S.sweep(f"moust{s}", [face.at(s * 0.04, 0.60, 0.008), face.at(s * 0.32, 0.625, 0.010), face.at(s * 0.52, 0.69, 0.012) + V((s * L * 0.2, 0, -L * 0.3))],
                    [0.013, 0.013, 0.0], m, seg=5, sub=2, uv=(2, 1)) for s in (-1, 1)]


def helm_open(face, armor, trim, cheek=0.80):
    """Yanak korumalı antik miğfer, alın bandı ve burunluk."""
    line = lambda a: lerp(lerp(0.355, cheek, smoothstep(0.62, 0.86, abs(a))), 0.70, smoothstep(1.3, 1.8, abs(a)))
    out = [face.cap("helm", armor, 0.024, line, seg=30, rows=12, uv=None)]
    pts = [face.at(a, 0.345, 0.030) for a in (-1.5, -1.0, -0.5, 0, 0.5, 1.0, 1.5)]
    out.append(S.sweep("helmband", pts, [0.010] + [0.013] * 5 + [0.010], trim, seg=5, sub=2))
    out.append(S.sweep("nasal", [face.at(0, 0.33, 0.034), face.at(0, 0.45, 0.030), face.at(0, 0.535, 0.022)], [0.014, 0.011, 0.007], trim, seg=5, sub=2))
    return out


def helm_closed(face, armor, trim, eye):
    """Kapalı miğfer: ışıyan göz yarığı, nefes delikleri, çene plakası."""
    out = [face.cap("helm", armor, 0.026, lambda a: lerp(0.93, 0.78, smoothstep(1.0, 1.8, abs(a))), seg=28, rows=14, uv=None)]
    out.append(S.sweep("visorslit", [face.at(a, 0.45, 0.027) for a in (-0.85, -0.4, 0, 0.4, 0.85)], [0.006, 0.014, 0.015, 0.014, 0.006], eye, seg=5, sub=2))
    for t, r in ((0.40, 0.011), (0.50, 0.009)):
        out.append(S.sweep(f"visor{t}", [face.at(a, t, 0.032) for a in (-1.05, -0.5, 0, 0.5, 1.05)], [r] * 5, trim, seg=5, sub=2))
    out.append(S.sweep("ridge", [face.at(0, t, 0.034) for t in (0.02, 0.2, 0.36)] , [0.012, 0.014, 0.010], trim, seg=5, sub=2))
    out.append(S.sweep("keel", [face.at(0, t, 0.030) for t in (0.52, 0.66, 0.82, 0.93)], [0.010, 0.017, 0.014, 0.0], armor, seg=5, sub=2))
    for s in (-1, 1):
        for q in range(3):
            out.append(S.orb(f"breath{s}{q}", face.at(s * (0.42 + 0.17 * q), 0.68, 0.027), (0.006, 0.006, 0.013), S.dark(), 5, 4))
    return out


def plume(face, material, color, tip, n=13, size=0.15, side=False):
    """Miğfer sorgucu: başın orta çizgisinde tüy yelpazesi."""
    out = []
    for k in range(n):
        t = k / (n - 1)
        ang = lerp(-0.55, 2.35, t)
        d = V((0, math.sin(ang), math.cos(ang)))
        p = face.c + V((0, d.y * (face.d + 0.028), d.z * (face.h + 0.030)))
        if side:
            d, p = V((d.y, 0, d.z)), face.c + V((d.y * (face.w + 0.028), 0, d.z * (face.h + 0.030)))
        q = (d + V((0, 0.55, 0.0 if t < 0.6 else -0.35))).normalized()
        L = size * (0.75 + 0.45 * math.sin(t * math.pi) + 0.35 * t)
        for w in (-1, 1):
            out.append(S.feather(f"plume{k}{w}", p + V((w * 0.007, 0, 0)), q, L, 0.075, V((w, 0, 0)), material, color, tip, bend=-0.04 * w))
    return out


def temple_wings(face, material, c0, c1, size=0.17):
    out = []
    for s in (-1, 1):
        b = face.at(s * 1.45, 0.36, 0.030)
        for k in range(5):
            a = lerp(0.35, 1.35, k / 4)
            d = V((s * 0.75, 0.6 * math.cos(a), math.sin(a)))
            out.append(S.feather(f"twing{s}{k}", b + V((0, 0.01 * k, 0.004 * k)), d, size * lerp(0.7, 1.15, k / 4), 0.06, V((s * 0.4, -1, 0)), material, c0, c1))
        out.append(S.orb(f"tboss{s}", b, 0.022, material, 7, 5))
    return out


def hood(face, m, deep=0.0, seg=28):
    """Başlık: yüzü gölgede bırakan geniş ağız, arkada sarkan uç, omuz atkısı."""
    A = [j / seg * TAU - math.pi for j in range(seg)]
    rows = 12

    def line(a):
        return lerp(0.24, 1.0, smoothstep(0.62, 0.98, abs(a)))

    P = []
    for i in range(rows + 1):
        row = []
        for a in A:
            t = line(a) * i / rows
            p = face.at(a, min(t, 0.97), 0.040)
            f = smoothstep(1.3, 0.55, abs(a))
            p += V((0, -0.035 - 0.04 * deep, 0.008)) * f * smoothstep(0.08, 0.3, t)
            bk = gauss(abs(abs(a) - math.pi), 0.8)
            p += V((0, 0.07 * bk * gauss(t - 0.22, 0.16), 0.055 * bk * gauss(t - 0.14, 0.14)))
            p.x *= 1 + 0.10 * smoothstep(0.55, 1.0, t)
            row.append(p)
        P.append(row)
    out = [S.grid("hood", P, m, wrap=True, tint=lambda i, j: (0.93 + 0.07 * math.cos(j * 1.9),) * 3)]
    rim = [P[-1][j] for j in range(seg) if abs(A[j]) < 1.05]
    out.append(S.sweep("hoodrim", rim, [0.012] * len(rim), m, seg=5, sub=1))
    return out


def mantle(m, trim=None, w=0.285, z=1.40):
    """Omuzları örten kısa atkı."""
    f = lambda a, t: 1 + 0.05 * t * math.cos(a * 7)
    out = [S.loft("mantle", [(0, 0.01, 1.665, 0.085, 0.088), (0, 0.01, 1.60, 0.165, 0.125), (0, 0.0, 1.53, w * 0.97, 0.185), (0, 0.0, z, w * 1.1, 0.222)],
                  m, seg=24, fold=f, cap=(False, False), sub=2)]
    if trim:
        out.append(S.loft("mantlehem", [(0, 0.01, z + 0.035, w * 1.088 + 0.006, 0.224), (0, 0.0, z - 0.004, w * 1.1 + 0.008, 0.231)], trim, seg=24, fold=lambda a, t: f(a, 1), cap=(False, False)))
    return out


def halo(kind, m, c=(0, 0.075, 2.075)):
    """ring: eğik halka · rays: ışın tacı · broken: kopuk · double: iç içe · blaze: alevli."""
    c = V(c)
    ax = (0, 0.38, 1)
    if kind == "ring":
        return [S.ring("halo", c, 0.165, 0.014, m, ax, seg=26)]
    if kind == "double":
        return [S.ring("halo", c, 0.165, 0.011, m, ax, seg=26), S.ring("halo2", c + V((0, 0.015, 0.045)), 0.105, 0.008, m, ax, seg=20)]
    if kind == "broken":
        out = [S.ring("halo", c, 0.165, 0.014, m, ax, seg=26, arc=(0.80, 1.42)), S.ring("halo2", c + V((-0.03, -0.01, 0.022)), 0.165, 0.013, m, (0.12, 0.42, 1), seg=26, arc=(0.47, 0.60))]
        out.append(S.orb("haloshard", c + V((0.05, -0.17, 0.05)), (0.022, 0.010, 0.012), m, 5, 4))
        return out
    c = V((0, 0.135, 1.90))
    out = [S.ring("halo", c, 0.205, 0.011, m, (0, 1, 0), seg=28)]
    n = 16 if kind == "rays" else 14
    for k in range(n):
        a = k / n * TAU
        d = V((math.sin(a), 0, math.cos(a)))
        if d.z < -0.75:
            continue
        L = 0.085 if k % 2 else 0.145
        if kind == "blaze":
            s = V((d.z, 0, -d.x))
            out.append(S.sweep(f"ray{k}", [c + d * 0.20, c + d * (0.20 + L * 0.5) + s * 0.02, c + d * (0.21 + L) - s * 0.012], [0.026, 0.02, 0], m, seg=4, sub=2, flat=0.5, up=(0, 1, 0)))
        else:
            out.append(S.sweep(f"ray{k}", [c + d * 0.212, c + d * (0.212 + L)], [0.015, 0.0], m, seg=4, sub=1, flat=0.5, up=(0, 1, 0)))
    return out


def crown(face, m, gem=None, n=8, h=0.09, tilt=0.0):
    """Taç: alın bandı, sivri uçlar ve taşlar."""
    c = face.c + V((0, 0.004, face.h * 0.52))
    r = face.w * 0.98 + 0.018
    ry = face.d * 0.94 + 0.018
    P = [[c + V((math.sin(a) * (r + g), -math.cos(a) * (ry + g), z)) for a in (j / (n * 4) * TAU for j in range(n * 4))]
         for g, z in ((0.0, -0.004), (0.010, 0.0), (0.012, 0.034), (0.004, 0.038))]
    out = [S.grid("crownband", P, m, wrap=True)]
    for k in range(n):
        a = k / n * TAU
        d = V((math.sin(a) * r, -math.cos(a) * ry, 0))
        hh = h * (1.0 if k % 2 == 0 else 0.62)
        e = d.normalized()
        out.append(S.sweep(f"crownp{k}", [c + d + V((0, 0, 0.03)), c + d + e * 0.012 + V((0, 0, 0.03 + hh * 0.55)), c + d + e * 0.030 + V((0, 0, 0.03 + hh))],
                           [0.026, 0.015, 0.004], m, seg=4, sub=1, flat=0.45, up=e))
        out.append(S.orb(f"crownb{k}", c + d + e * 0.031 + V((0, 0, 0.034 + hh)), 0.011, m, 6, 4))
        if gem and k % 2 == 0:
            out.append(S.orb(f"crowng{k}", c + d * 1.0 + e * 0.014 + V((0, 0, 0.018)), 0.012, gem, 6, 4))
    return out


def horns(face, m, dirs, r=0.034, a=0.75, t=0.24, seg=7):
    """Çift boynuz: dirs sağ boynuzun adım vektörleri."""
    out = []
    for s in (-1, 1):
        p = [face.at(s * a, t, -0.006)]
        for d in dirs:
            p.append(p[-1] + V((s * d[0], d[1], d[2])))
        n = len(p) - 1
        out.append(S.sweep(f"horn{s}", p, [r * (1 - (k / n) ** 1.3) for k in range(n + 1)], m, seg=seg, sub=4,
                           tint=lambda q: (lambda c: (c, c * 0.97, c * 0.93))((0.72 + 0.28 * q) * (1 - 0.22 * (math.sin(q * 46) > 0.35)))))
    return out


# ---------------------------------------------------------------- silahlar
# Sap noktası h, sap yönü g (yukarı). Hepsi silahı tutan kolun grubuna eklenir.

def _axis(g):
    g = V(g).normalized()
    s = g.cross(V((0, 1, 0))).normalized()
    return g, s


def spear(h, g, m, L=1.95, low=0.85, jag=False):
    g, s = _axis(g)
    a, b = V(h) - g * low, V(h) + g * (L - low)
    out = [S.sweep("pole", [a, a.lerp(b, 0.5), b], [0.016, 0.018, 0.015], m["wood"], seg=7, sub=1),
           S.blade("spearhead", b - g * 0.01, b + g * 0.34, 0.056, m["steel"], thick=0.25, waist=-0.25),
           S.lathe("socket", [(0.018, -0.09), (0.030, -0.03), (0.020, 0.03)], b, g, m["trim"], seg=8),
           S.sweep("butt", [a + g * 0.05, a - g * 0.07], [0.024, 0.0], m["trim"], seg=6, sub=1)]
    if jag:
        for q in (-1, 1):
            out.append(S.sweep(f"barb{q}", [b + g * 0.02, b + s * q * 0.09 + g * 0.0, b + s * q * 0.12 - g * 0.09], [0.022, 0.016, 0], m["steel"], seg=4, sub=2))
    else:
        for q in (-1, 1):
            out.append(S.sweep(f"lug{q}", [b - g * 0.04, b + s * q * 0.07 + g * 0.01], [0.014, 0.0], m["trim"], seg=5, sub=1))
    return out


def sword(h, g, m, L=0.95, w=0.040, flame=None, great=False, guard="wing"):
    g, s = _axis(g)
    h = V(h)
    t = h + g * 0.075
    out = [S.sweep("hilt", [h - g * (0.17 if great else 0.10), h, t], [0.014, 0.017, 0.014], m["leather"], seg=7, sub=1),
           S.orb("pommel", h - g * (0.19 if great else 0.115), 0.026, m["trim"], 8, 6)]
    for q in (-1, 1):
        end = {"wing": s * q * 0.17 + g * 0.05, "flat": s * q * 0.16, "claw": s * q * 0.14 + g * 0.10}[guard]
        out.append(S.sweep(f"guard{q}", [t, t + s * q * 0.09 - g * 0.004, t + end], [0.022, 0.018, 0.010], m["trim"], seg=6, sub=2, flat=0.7, up=(0, 1, 0)))
    out.append(S.orb("guardgem", t + V((0, -0.020, 0)), 0.017, m["glow"], 6, 5))
    if flame:
        out.append(S.blade("blade", t, t + g * L * 0.9, w * 0.7, m["glow"], thick=0.22))
        out += S.flames("fire", t + g * 0.03, t + g * L, flame, w=w * 1.35, n=8)
    else:
        out.append(S.blade("blade", t, t + g * L, w, m["steel"], thick=0.22))
        out.append(S.blade("fuller", t + V((0, -w * 0.13, 0)), t + g * L * 0.72 + V((0, -w * 0.13, 0)), w * 0.26, m["trim"], thick=0.5))
    return out


def round_shield(h, m, r=0.27, face=(-0.35, -1, 0.05), emblem="sun"):
    ax = V(face).normalized()
    c = V(h) + ax * 0.055
    f = S.aim(ax)
    out = [S.lathe("shield", [(0.0, 0.055), (r * 0.35, 0.050), (r * 0.7, 0.030), (r * 0.94, 0.0), (r * 0.94, -0.014), (r * 0.5, 0.018), (0.0, 0.03)], c, ax, m["armor"], seg=24),
           S.ring("shieldrim", c, r * 0.96, 0.017, m["trim"], ax, seg=24),
           S.lathe("boss", [(0.0, 0.095), (0.030, 0.088), (0.050, 0.062), (0.058, 0.040)], c, ax, m["trim"], seg=12)]
    n = 8 if emblem == "sun" else 4
    for k in range(n):
        a = k / n * TAU + (0.0 if n == 8 else 0)
        d = f @ V((math.cos(a), math.sin(a), 0))
        L = r * (0.80 if k % 2 == 0 or n == 4 else 0.58)
        out.append(S.sweep(f"emb{k}", [c + d * 0.05 + ax * 0.056, c + d * r * 0.45 + ax * 0.050, c + d * L + ax * 0.024], [0.016, 0.021, 0.0], m["trim"], seg=4, sub=1, flat=0.6, up=ax))
    return out


def tower_shield(h, m, w=0.25, H=0.92):
    """Kule kalkan: kavisli gövde, kenar pervazı ve kanat kabartması."""
    c = V(h) + V((-0.03, -0.075, -0.10))
    rows, cols = 11, 9

    def at(i, j, g=0.0):
        v, u = i / (rows - 1), j / (cols - 1) * 2 - 1
        z = lerp(H * 0.5, -H * 0.5, v)
        ww = w * (1 - 0.72 * smoothstep(0.62, 1.0, v) ** 1.5)
        if v < 0.08:
            z += 0.05 * (1 - abs(u))
        return c + V((u * ww, -g + 0.10 * u * u * (ww / w), z))

    front = [[at(i, j, 0.012) for j in range(cols)] for i in range(rows)]
    out = [S.grid("shield", front, m["armor"]), S.grid("shieldback", [[at(i, j, -0.006) for j in range(cols)] for i in range(rows)][::-1], m["leather"])]
    edge = [at(0, j) for j in range(cols)] + [at(i, cols - 1) for i in range(1, rows)] + [at(rows - 1, j) for j in range(cols - 2, -1, -1)] + [at(i, 0) for i in range(rows - 2, -1, -1)]
    out.append(S.sweep("shieldrim", edge, [0.017] * len(edge), m["trim"], seg=5, sub=1))
    b = c + V((0, -0.022, 0.12))
    out.append(S.orb("shieldgem", b, (0.045, 0.022, 0.055), m["glow"], 9, 6))
    for s in (-1, 1):
        for k in range(4):
            a = math.radians(lerp(-35, 50, k / 3))
            d = V((s * math.cos(a), 0.12, math.sin(a)))
            out.append(S.feather(f"embf{s}{k}", b + d * 0.045, d, 0.165, 0.05, V((0, -1, 0)), m["trim"], (1, 1, 1), (0.85, 0.85, 0.85), bend=0.12))
    out.append(S.sweep("spine", [c + V((0, -0.016, 0.03)), c + V((0, -0.020, -0.2)), c + V((0, -0.014, -0.43))], [0.016, 0.014, 0.004], m["trim"], seg=5, sub=1))
    return out


def bow(h, m, H=0.66, string=True):
    """Uçları geri kıvrık yay (sol el)."""
    h = V(h)
    out = []
    for q in (-1, 1):
        pts = [h, h + V((0, -0.045, q * H * 0.32)), h + V((0, 0.03, q * H * 0.68)), h + V((0, 0.115, q * H * 0.92)), h + V((0, 0.085, q * H * 1.04))]
        out.append(S.sweep(f"bow{q}", pts, [0.019, 0.024, 0.020, 0.014, 0.004], m["trim"], seg=6, sub=3, flat=0.65, up=(1, 0, 0)))
        out.append(S.ring(f"bowband{q}", h + V((0, -0.022, q * 0.10)), 0.020, 0.007, m["glow"], (0, -0.2, 1), seg=8, sides=4))
    if string:
        out.append(S.sweep("string", [h + V((0, 0.115, -H * 0.92)), h + V((0, 0.115, H * 0.92))], [0.0045, 0.0045], m["glow"], seg=4, sub=1))
    return out


def arrow(h, g, m, L=0.62):
    g, s = _axis(g)
    h = V(h)
    out = [S.sweep("arrow", [h - g * L * 0.35, h + g * L * 0.6], [0.007, 0.007], m["wood"], seg=5, sub=1),
           S.blade("arrowhead", h + g * L * 0.58, h + g * L * 0.76, 0.024, m["glow"], thick=0.4)]
    for q in range(3):
        d = Matrix.Rotation(q * TAU / 3, 3, g) @ s
        out.append(S.feather(f"fletch{q}", h - g * L * 0.35 + d * 0.012, g, 0.12, 0.04, d.cross(g), m["feather"], (1, 1, 1), (0.8, 0.8, 0.8)))
    return out


def quiver(m, s=1):
    a, b = V((s * -0.10, 0.20, 1.12)), V((s * 0.17, 0.21, 1.66))
    d = (b - a).normalized()
    out = [S.sweep("quiver", [a, a.lerp(b, 0.5), b], [0.050, 0.060, 0.068], m["leather"], seg=9, sub=1),
           S.ring("quiverrim", b, 0.068, 0.010, m["trim"], d, seg=10), S.ring("quiverrim2", a.lerp(b, 0.2), 0.056, 0.008, m["trim"], d, seg=10)]
    for k in range(5):
        p = b + V((0.024 * math.cos(k * 1.25), 0.024 * math.sin(k * 1.25), 0))
        for r in range(2):
            n = Matrix.Rotation(r * 1.57 + k, 3, d) @ d.orthogonal()
            out.append(S.feather(f"qf{k}{r}", p, d, 0.17, 0.045, n, m["feather"], (1, 1, 1), m["tipc"]))
    return out


def staff(h, g, m, head="gem", L=1.85, low=0.95):
    g, s = _axis(g)
    a, b = V(h) - g * low, V(h) + g * (L - low)
    out = [S.sweep("staff", [a, a.lerp(b, 0.3), a.lerp(b, 0.7), b], [0.019, 0.021, 0.018, 0.022], m["wood"], seg=7, sub=2)]
    if head == "gem":
        c = b + g * 0.10
        out.append(S.orb("staffgem", c, (0.050, 0.050, 0.078), m["glow"], 6, 5))
        for k in range(4):
            d = Matrix.Rotation(k * TAU / 4 + 0.4, 3, g) @ s
            out.append(S.sweep(f"prong{k}", [b - g * 0.02, b + d * 0.075 + g * 0.05, b + d * 0.066 + g * 0.15, b + d * 0.018 + g * 0.23], [0.016, 0.014, 0.011, 0.0], m["trim"], seg=5, sub=3))
    elif head == "serpent":  # şifa asası: dolanan yılan
        pts = [a.lerp(b, lerp(0.42, 1.0, k / 16)) + (Matrix.Rotation(k * 1.15, 3, g) @ s) * 0.036 for k in range(17)]
        tip = pts[-1] + V((0, -0.05, 0.05))
        out.append(S.sweep("serpent", pts + [tip, tip + V((0, -0.05, 0.0))], [0.004] + [0.017] * 15 + [0.017, 0.020, 0.008], m["green"], seg=6, sub=2))
        out.append(S.orb("staffgem", b + g * 0.075, 0.052, m["glow"], 9, 7))
        for q in (-1, 1):
            for k in range(3):
                an = math.radians(lerp(10, 70, k / 2))
                out.append(S.feather(f"cad{q}{k}", b, s * q * math.cos(an) + g * math.sin(an), 0.17, 0.045, V((0, -1, 0)), m["trim"], (1, 1, 1), (0.8, 0.8, 0.8)))
    return out


def scythe(h, g, m):
    """Uzun tırpan: kemik mafsal, hilal namlu."""
    g, s = _axis(g)
    h = V(h)
    a, b = h - g * 0.95, h + g * 1.08
    out = [S.sweep("snath", [a, a.lerp(b, 0.33) + s * 0.025, a.lerp(b, 0.66) - s * 0.02, b], [0.017, 0.020, 0.018, 0.020], m["wood"], seg=7, sub=3)]
    P = []
    for i in range(13):
        t = i / 12
        an = lerp(0.12, 1.75, t)
        r = 0.66
        o0 = b + s * -(math.sin(an) * r) + g * (r * math.cos(an) - r * 0.93)
        w = 0.105 * (1 - t) ** 0.7 + 0.002
        o1 = o0 + (s * math.sin(an) - g * math.cos(an)) * w
        P.append([o0 + V((0, -0.010 * (1 - t), 0)), o1, o0 + V((0, 0.010 * (1 - t), 0))])
    out.append(S.grid("scythe", P, m["steel"], wrap=True))
    out.append(S.sweep("scytheedge", [r[1] for r in P[::2]], [0.007] * 6 + [0.0], m["glow"], seg=4, sub=1))
    out.append(S.orb("joint", b, (0.045, 0.035, 0.05), m["bone"], 8, 6))
    out.append(S.sweep("spurr", [b, b + s * 0.07 + g * 0.05, b + s * 0.10 + g * 0.14], [0.026, 0.018, 0.0], m["bone"], seg=5, sub=2))
    return out


def trumpet(h, m):
    """Kıyamet borusu: uzun boru, geniş ağız, asılı flama."""
    h = V(h)
    d = V((0.52, -0.52, 0.68)).normalized()
    a = h - d * 0.30
    out = [S.sweep("horn", [a, h, h + d * 0.45, h + d * 0.62, h + d * 0.74, h + d * 0.78], [0.013, 0.017, 0.026, 0.045, 0.092, 0.125], m["trim"], seg=14, sub=3, cap=(True, False)),
           S.orb("mouthpiece", a, 0.024, m["trim"], 8, 6)]
    for t in (0.10, 0.34):
        out.append(S.ring(f"hornband{t}", h + d * t, 0.027, 0.008, m["armor"], d, seg=10))
    P = [[h + d * lerp(0.08, 0.42, u) + V((0.02 * math.sin(v * 5 + u * 3), 0.03 * v, -v * (0.36 - 0.09 * (abs(u - 0.5) < 0.2) * (v > 0.9)))) for u in (0, 0.25, 0.5, 0.75, 1)] for v in (0, 0.25, 0.5, 0.75, 1.0)]
    out.append(S.grid("banner", P, m["cloak"]))
    return out


def chain(pts, r, m, thick=0.007, n=12, name="chain"):
    """Zincir: sırayla dönen baklalar."""
    path = [V(p) for p in S.spline([tuple(V(p)) for p in pts], 12)]
    out = []
    for k in range(n):
        f = k / max(1, n - 1) * (len(path) - 1)
        i = min(int(f), len(path) - 2)
        p = path[i].lerp(path[i + 1], f - i)
        d = (path[i + 1] - path[i]).normalized()
        x = d.orthogonal().normalized()
        ax = x if k % 2 else d.cross(x)
        out.append(S.ring(f"{name}{k}", p, r, thick, m, ax, seg=7, sides=4))
    return out


# ---------------------------------------------------------------- figür

WHITE = (0.93, 0.91, 0.86)
GOLD = (0.90, 0.68, 0.24)
SKIN = (0.90, 0.71, 0.58)

BASE = dict(seed=1, robe=WHITE, trim=GOLD, armor=(0.82, 0.82, 0.84), steel=(0.86, 0.89, 0.94), skin=SKIN, hair=(0.86, 0.64, 0.30),
            leather=(0.42, 0.26, 0.14), wood=(0.46, 0.30, 0.17), cloak=None, wing=(1.0, 0.98, 0.93), wing_tip=(0.72, 0.74, 0.82),
            wing_cover=None, eye=(0.45, 0.80, 1.0), glow=(1.0, 0.78, 0.30), green=(0.25, 0.55, 0.30),
            halo="ring", wings=1, span=1.0, lift=0.62, fold=0.0, sleeve="short", wide=0.0, lower="robe", chest="cuirass", muscle=1.0,
            pauldrons=2, paul_size=1.0, spikes=0, head="long", face={}, helm=None, hood=False, brows=True,
            hand_r=(0.37, -0.25, 1.14), hand_l=(-0.37, -0.23, 1.12), axis_r=(0.05, -0.08, 1), axis_l=(0, 0, 1))


def mats(o):
    k, s = o["key"], o["seed"]
    m = dict(
        robe=S.mat(f"{k}-robe", o["robe"], "cloth", s, double=True), trim=S.mat(f"{k}-trim", o["trim"], "metal", s + 1, 32, double=True),
        armor=S.mat(f"{k}-armor", o["armor"], "metal", s + 2, double=True), steel=S.mat(f"{k}-steel", o["steel"], "metal", s + 3, 32, double=True),
        skin=S.mat(f"{k}-skin", o["skin"], "skin", s + 4, 32), hair=S.mat(f"{k}-hair", o["hair"], "hair", s + 5, 32, double=True),
        leather=S.mat(f"{k}-leather", o["leather"], "cloth", s + 6, 32, double=True), wood=S.mat(f"{k}-wood", o["wood"], "hair", s + 7, 32),
        feather=S.mat(f"{k}-feather", (0.97, 0.97, 0.97), "feather", s + 8, 32, color2=(0.97, 0.97, 0.97), emit=0.0, double=True), glow=S.glow(f"glow-{k}", o["glow"]),
        eye=S.glow(f"glow-{k}-eye", o["eye"], 1.5), white=S.mat(f"{k}-white", (0.95, 0.93, 0.88), "skin", s, 16), tipc=o["wing_tip"],
        bone=S.mat(f"{k}-bone", (0.84, 0.77, 0.62), "bone", s + 9, 32), green=S.mat(f"{k}-green", o["green"], "scale", s + 10, 32))
    m["cloak"] = S.mat(f"{k}-cloak", o["cloak"], "cloth", s + 11, double=True) if o["cloak"] else m["robe"]
    cv = o["wing_cover"] or o["wing"]
    mid = tuple(lerp(a, b, 0.35) for a, b in zip(cv, o["wing_tip"]))
    m["wing"] = S.mat(f"{k}-wing", o["wing"], "feather", s + 8, 32, color2=o["wing_tip"], emit=0.32, double=True)
    m["cover"] = S.mat(f"{k}-cover", cv, "feather", s + 8, 32, color2=mid, emit=0.32, double=True)
    m["down"] = S.mat(f"{k}-down", cv, "skin", s + 13, 32, emit=0.32, double=True)
    m["dark"] = S.mat(f"{k}-dark", (0.20, 0.16, 0.18), "bone", s + 12, 32)
    m["ruby"] = S.glow(f"glow-{k}-ruby", (0.95, 0.10, 0.14), 0.9)
    m["star"] = S.glow(f"glow-{k}-star", (1.0, 0.95, 0.80), 1.8)
    m["flame"] = S.mat("flame", (1.0, 0.86, 0.32), "flame", 5, 32, color2=o.get("flame", (0.95, 0.20, 0.03)), emit=1.5, double=True)
    return m


def figure(o):
    """Tariften figürü kurar; (Figure, malzemeler, yüz) döndürür. Silahlar ve
    işaretler tarifin extra(f, o, m, face) işlevinde eklenir."""
    f = S.Figure(o["key"])
    m = mats(o)
    # gövde ve alt
    f.add("Body", torso(o, m["robe"] if o["chest"] != "bare" else m["skin"], muscle=1.0 if o["chest"] == "bare" else 0.0, hi=1.6))
    f.add("Body", S.sweep("neck", [(0, 0.02, 1.55), (0, 0.012, 1.64), (0, -0.002, 1.76)], [0.078, 0.060, 0.058] if o["helm"] != "closed" else [0.098, 0.080, 0.074], m["skin" if o["helm"] != "closed" else "armor"], seg=10, sub=2))
    if o["chest"] == "cuirass":
        f.add("Body", torso(o, m["armor"], grow=0.020, lo=1.05, hi=1.58, muscle=o["muscle"], name="cuirass", seg=34))
        f.add("Body", S.ring("collar", (0, 0.008, 1.590), 0.105, 0.014, m["trim"], (0, -0.18, 1), seg=16))
    elif o["chest"] == "robe":  # çapraz kumaş ve yaka
        for s in (-1, 1):
            pts = [(s * 0.075, 0.03, 1.625), (s * 0.095, -0.115, 1.53), (s * 0.045, -0.166, 1.40), (0.0, -0.168 - 0.004 * s, 1.24), (0.0, -0.140 - 0.004 * s, 1.10)]
            f.add("Body", S.sweep(f"lapel{s}", pts, [0.020, 0.027, 0.025, 0.022, 0.018], m["trim"], seg=6, sub=3, flat=0.35, up=(0, -1, 0.2)))
    if o["lower"] == "robe":
        f.add("Body", robe(o, m["robe"], m["trim"], flare=o.get("flare", 1.0), ragged=o.get("ragged", 0.0)))
        for s in (-1, 1):
            f.add("Body", S.sweep(f"toe{s}", [(s * 0.12, -0.18, 0.035), (s * 0.13, -0.30, 0.03), (s * 0.135, -0.385, 0.02)], [0.045, 0.046, 0.026], m["leather"], seg=8, sub=2, flat=0.65))
    else:
        f.add("Body", legs(o, m["skin"] if o["lower"] in ("skirt", "bare") else m["armor"], m["armor"], m["trim"], m["leather"], bare=o["lower"] == "bare"))
        f.add("Body", pteruges(m["leather"] if o["lower"] != "tunic" else m["robe"], m["trim"], L=o.get("skirt", 0.34)))
        if o["lower"] in ("skirt", "tunic"):
            f.add("Body", S.loft("tunic", [(0, 0, 1.08, 0.17, 0.135), (0, 0, 0.9, 0.215, 0.175), (0, 0, 0.62, 0.255, 0.215)], m["robe"], seg=26, cap=(True, False), sub=2,
                                 fold=lambda a, t: 1 + 0.06 * t * math.cos(a * 9)))
    f.add("Body", belt(o, m["trim"], m["glow"]))
    if o.get("tabard"):
        f.add("Body", tabard(m["cloak"], m["trim"], y=-0.215 if o["lower"] != "robe" else -0.19, sag=0.09 if o["lower"] != "robe" else 0.15))
    if o["cloak"] and o.get("cape", True):
        f.add("Body", cape(m["cloak"], trim=m["trim"] if o.get("cape_trim", True) else None, ragged=o.get("cape_ragged", 0.0), hem=o.get("cape_hem", 0.08), flare=o.get("cape_flare", 1.0)))
    # kollar
    broad = o.get("broad", 1.0)
    for s, side in ((-1, "l"), (1, "r")):
        opened = o.get(f"open_{side}")
        f.arm(s, arm(s, o[f"hand_{side}"], m["skin"], sleeve=m["robe"] if o["sleeve"] else None, plate=m["armor"] if o.get("brace", True) else None,
                     trim=m["trim"], axis=o[f"axis_{side}"], broad=broad, thick=o.get("thick", 1.0), wide=o["wide"], open_hand=opened, claw=m["bone"] if o.get("claws") else None))
        f.pivot["ArmL" if s < 0 else "ArmR"] = V((s * 0.235 * broad, 0.0, 1.525))
        if o["pauldrons"] and o.get("paul_side", s) == s:
            f.add("Body", pauldron(s, m["armor"], m["trim"], o["paul_size"], o["pauldrons"], o["spikes"], at=(s * 0.245 * broad, 0.0, 1.535)))
    # kanatlar
    pairs = {0: (), 1: ((0.0, 1.0, o["lift"], o["fold"]),), 2: ((0.03, 1.0, 0.72, 0.0), (-0.14, 0.78, 0.18, 0.05)),
             3: ((0.08, 0.92, 0.88, 0.15), (-0.06, 1.0, 0.42, 0.0), (-0.26, 0.74, -0.06, 0.3))}[o["wings"]]
    for q, (dz, k, lift, fold) in enumerate(pairs):
        for s in (-1, 1):
            root = V((s * 0.075, 0.14 + 0.035 * q, 1.44 + dz))
            f.wing(s, S.feather_wing(s, root, m["wing"], m["cover"], span=k * o["span"], lift=lift, fold=fold, ragged=o.get("tatter", 0),
                                     seed=o["seed"] + q * 2 + (s > 0), bone=m["down"], count=10 if o["wings"] < 3 else 8))
            f.pivot.setdefault("WingL" if s < 0 else "WingR", root)
    # baş
    if o.get("custom_head"):
        face = o["custom_head"](f, o, m)
    else:
        face = S.Face((0, -0.022, 1.865), m["skin"], **o["face"])
        head, jaw, hinge = face.build(eye=m["white"] if o.get("whites", True) else m["eye"], iris=m["eye"] if o.get("whites", True) else None, lid=o.get("lids"))
        f.add("Head", head).add("Jaw", jaw)
        f.pivot["Jaw"] = hinge
        if o["brows"]:
            f.add("Head", face.brows(m["hair"], slant=o.get("slant", 0.0)))
    f.pivot["Head"] = V((0, 0.0, 1.70))
    if o["helm"] == "closed":
        f.parts["Jaw"].clear()
        f.add("Head", helm_closed(face, m["armor"], m["trim"], m["eye"]))
    elif o["helm"] == "open":
        f.add("Head", helm_open(face, m["armor"], m["trim"]))
    if o["hood"]:
        f.add("Head", hood(face, m["cloak"], deep=o.get("deep", 0.0)))
        f.add("Body", mantle(m["cloak"], m["trim"]))
    if not o["helm"] and not o["hood"]:
        if o["head"] == "long":
            f.add("Head", hair_long(face, m["hair"], L=o.get("hair_len", 0.42), wave=o.get("wave", 0.03)))
        elif o["head"] == "short":
            f.add("Head", hair_short(face, m["hair"]))
    if o.get("beard"):
        f.add("Jaw" if f.parts["Jaw"] else "Head", beard(face, m["hair"], o["beard"]))
        f.add("Head", moustache(face, m["hair"]))
    if o["halo"]:
        f.add("Head", halo(o["halo"], m["glow"]))
    if o.get("extra"):
        o["extra"](f, o, m, face)
    if o.get("slouch"):
        f.bend(o["slouch"])
    return f, m, face


# ---------------------------------------------------------------- tarifler

def x_guard(f, o, m, face):
    f.add("Head", plume(face, m["feather"], (0.95, 0.72, 0.24), (0.70, 0.36, 0.08)))
    f.arm(1, spear(o["hand_r"], o["axis_r"], m))
    f.arm(-1, round_shield(o["hand_l"], m))


def x_archer(f, o, m, face):
    f.arm(-1, bow(o["hand_l"], m))
    f.arm(1, arrow(o["hand_r"], o["axis_r"], m))
    f.add("Body", quiver(m))
    f.add("Body", S.sweep("strap", [(0.20, 0.10, 1.57), (0.10, -0.135, 1.50), (-0.06, -0.165, 1.28), (-0.17, -0.06, 1.10)], [0.022] * 4, m["leather"], seg=5, sub=3, flat=0.35, up=(0, -1, 0)))
    c = face.c + V((0, 0.0, 0.052))
    f.add("Head", S.ring("circlet", c, 0.122, 0.008, m["trim"], (0, 0.16, 1), seg=20, sides=4), S.orb("circletgem", face.at(0, 0.30, 0.026), 0.014, m["glow"], 6, 5))


def x_seraph(f, o, m, face):
    f.arm(1, sword(o["hand_r"], o["axis_r"], m, L=1.0, flame=m["flame"]))
    for k in range(5):  # göğüste yanan yürek
        a = lerp(-0.7, 0.7, k / 4)
        f.add("Body", S.sweep(f"heart{k}", [(0, -0.185, 1.42), (math.sin(a) * 0.05, -0.200, 1.47), (math.sin(a) * 0.075, -0.175, 1.45 + 0.10 * math.cos(a))], [0.024, 0.017, 0], m["flame"], seg=5, sub=2, uv=(1, 0.95)))
    c = face.c + V((0, 0, 0.05))
    f.add("Head", S.ring("circlet", c, 0.122, 0.009, m["trim"], (0, 0.16, 1), seg=20, sides=4))


def x_uriel(f, o, m, face):
    f.arm(1, sword(o["hand_r"], o["axis_r"], m, L=1.08, w=0.048, flame=m["flame"], great=True, guard="claw"))
    h = V(o["hand_l"])  # avuçta ateş
    for k in range(7):
        a = k * 2.4
        d = V((math.cos(a), math.sin(a), 0)) * 0.035
        f.arm(-1, S.sweep(f"fire{k}", [h + V((0, -0.02, 0.05)) + d * 0.6, h + V((0, -0.02, 0.12)) + d * 1.3, h + V((0, -0.02, 0.20 + 0.03 * (k % 3))) + d * 0.4], [0.026, 0.028, 0], m["flame"], seg=5, sub=2, uv=(1, 0.95)))
    for k in range(9):  # alev saçlar
        a = math.pi + (k / 8 * 2 - 1) * 1.7
        a = (a + math.pi) % TAU - math.pi
        p = face.at(a, 0.22, 0.01)
        d = (p - face.c).normalized()
        f.add("Head", S.sweep(f"fhair{k}", [p, p + d * 0.05 + V((0, 0.03, 0.05)), p + d * 0.05 + V((0.012 * (-1) ** k, 0.07, 0.15))], [0.030, 0.026, 0], m["flame"], seg=5, sub=2, uv=(1, 0.95)))


def x_sentinel(f, o, m, face):
    f.arm(1, sword(o["hand_r"], o["axis_r"], m, L=1.05, w=0.050, great=True, guard="flat"))
    f.arm(-1, tower_shield(o["hand_l"], m))
    f.add("Head", plume(face, m["feather"], (0.36, 0.52, 0.95), (0.12, 0.18, 0.50), side=True, size=0.12, n=11))


def x_michael(f, o, m, face):
    f.arm(1, sword(o["hand_r"], o["axis_r"], m, L=1.08, w=0.046))
    f.arm(-1, round_shield(o["hand_l"], m, r=0.30, emblem="sun"))
    f.add("Head", temple_wings(face, m["trim"], (1, 1, 1), (0.9, 0.9, 0.9), size=0.21))
    f.add("Head", plume(face, m["feather"], (0.86, 0.12, 0.08), (0.45, 0.03, 0.03), size=0.17))
    f.add("Body", S.lathe("medal", [(0, 0.022), (0.030, 0.017), (0.042, 0.0)], (0, -0.186, 1.50), (0, -1, 0.15), m["trim"], seg=12), S.orb("medalgem", (0, -0.212, 1.503), 0.018, m["glow"], 7, 5))


def x_gabriel(f, o, m, face):
    f.arm(1, trumpet(o["hand_r"], m))
    for s in (-1, 1):  # defne tacı
        for k in range(6):
            a = s * lerp(0.15, 1.6, k / 5)
            p = face.at(a, 0.29 + 0.02 * k, 0.026)
            f.add("Head", S.feather(f"laurel{s}{k}", p, V((s * math.cos(a), math.sin(abs(a)), 0.5)), 0.075, 0.035, (p - face.c), m["trim"], (1, 1, 1), (0.9, 0.9, 0.9)))
    h = V(o["hand_l"])  # müjde tomarı
    f.arm(-1, S.sweep("scroll", [h - V((0, 0, 0.13)), h + V((0, 0, 0.16))], [0.026, 0.026], m["white"], seg=9, sub=1),
          *[S.orb(f"scrollend{z}", h + V((0, 0, z)), (0.034, 0.034, 0.018), m["trim"], 8, 5) for z in (-0.14, 0.17)])
    P = [[h + V((x, -0.030 - 0.02 * math.sin(t * 4), 0.14 - 0.02 - t * 0.44)) for x in (-0.004, 0.05, 0.11)] for t in (0, 0.2, 0.4, 0.6, 0.8, 1)]
    f.arm(-1, S.grid("scrollpage", P, S.mat("gab-page", (0.93, 0.88, 0.72), "cloth", 9, 32, double=True)))


def x_raphael(f, o, m, face):
    f.arm(1, staff(o["hand_r"], o["axis_r"], m, head="serpent"))
    h = V(o["hand_l"]) + V((0, -0.01, 0.055))  # şifa kâsesi
    f.arm(-1, S.lathe("bowl", [(0.022, -0.02), (0.03, 0.0), (0.075, 0.025), (0.092, 0.065), (0.082, 0.065), (0.06, 0.03)], h, (0, 0, 1), m["trim"], seg=14),
          S.lathe("balm", [(0.0, 0.062), (0.05, 0.058), (0.082, 0.052)], h, (0, 0, 1), m["glow"], seg=12))
    f.add("Body", S.sweep("sash", [(0.21, 0.05, 1.57), (0.13, -0.15, 1.47), (-0.02, -0.180, 1.28), (-0.155, -0.10, 1.10)], [0.040, 0.044, 0.044, 0.034], m["cloak"], seg=6, sub=3, flat=0.3, up=(0, -1, 0)))


def x_azrael(f, o, m, face):
    f.arm(1, scythe(o["hand_r"], o["axis_r"], m))
    c = V((-0.125, -0.235, 0.86))  # kemerde kum saati
    f.add("Body", S.lathe("hourglass", [(0.034, 0.062), (0.030, 0.035), (0.006, 0.0), (0.030, -0.035), (0.034, -0.062)], c, (0, 0, 1), m["glow"], seg=9),
          S.lathe("hgtop", [(0, 0.012), (0.044, 0.010), (0.044, -0.004), (0, -0.004)], c + V((0, 0, 0.065)), (0, 0, 1), m["bone"], seg=9),
          S.lathe("hgbot", [(0, 0.012), (0.044, 0.010), (0.044, -0.004), (0, -0.004)], c - V((0, 0, 0.072)), (0, 0, 1), m["bone"], seg=9),
          chain([(-0.12, -0.17, 1.06), (-0.125, -0.21, 0.98), c + V((0, 0, 0.07))], 0.014, m["steel"], 0.005, 6))


def x_azazel(f, o, m, face):
    f.arm(1, staff(o["hand_r"], o["axis_r"], m, head="gem"))
    f.add("Head", horns(face, m["bone"], [(0.02, 0.0, 0.05), (0.03, 0.03, 0.05), (0.015, 0.05, 0.03)], r=0.022))
    h = V(o["hand_l"])  # avucunda dönen büyü halkaları
    c = h + V((0, -0.03, 0.12))
    f.arm(-1, S.orb("spell", c, 0.034, m["glow"], 8, 6), S.ring("spellr1", c, 0.075, 0.005, m["glow"], (0.3, 0.2, 1), seg=18, sides=4), S.ring("spellr2", c, 0.100, 0.004, m["glow"], (-0.5, 0.4, 0.8), seg=20, sides=4, arc=(0, 0.8)))
    f.add("Body", chain([(-0.17, -0.12, 1.55), (0, -0.215, 1.38), (0.17, -0.12, 1.55)], 0.022, m["trim"], 0.006, 13))
    f.add("Body", S.orb("amulet", (0, -0.215, 1.35), (0.026, 0.014, 0.036), m["glow"], 7, 5))


def x_semyaza(f, o, m, face):
    f.arm(-1, bow(o["hand_l"], m, H=0.74))
    f.arm(1, arrow(o["hand_r"], o["axis_r"], m))
    f.add("Body", quiver(m))
    f.add("Head", crown(face, m["trim"], m["glow"], n=6, h=0.075))
    for s in (-1, 1):  # gözcü: omuzlarda açık göz
        c = V((s * 0.268, -0.075, 1.575))
        f.add("Body", S.orb(f"watch{s}", c, (0.030, 0.018, 0.022), m["white"], 8, 5), S.orb(f"watchi{s}", c + V((0, -0.013, 0)), (0.012, 0.009, 0.015), m["glow"], 6, 5))


def x_lucifer(f, o, m, face):
    f.arm(1, sword(o["hand_r"], o["axis_r"], m, L=1.10, w=0.046, flame=m["flame"], guard="claw"))
    h = V(o["hand_l"]) + V((0, -0.03, 0.13))  # Seher Yıldızı
    f.arm(-1, S.orb("star", h, 0.036, m["star"], 8, 6))
    for k in range(8):
        a = k / 8 * TAU
        d = V((math.sin(a), 0, math.cos(a)))
        f.arm(-1, S.sweep(f"starray{k}", [h, h + d * (0.15 if k % 2 == 0 else 0.08)], [0.016, 0], m["star"], seg=4, sub=1))
    f.add("Head", horns(face, m["dark"], [(0.045, -0.01, 0.05), (0.04, 0.02, 0.08), (-0.005, 0.03, 0.09), (-0.035, 0.0, 0.07)], r=0.032, a=0.8))
    f.add("Head", S.ring("circlet", face.c + V((0, 0, 0.055)), 0.122, 0.009, m["trim"], (0, 0.16, 1), seg=20, sides=4))
    for s in (-1, 1):  # yüksek yaka
        P = [[V((s * lerp(0.05, 0.19, u), lerp(0.13, -0.045, u ** 2) + 0.05 * v, 1.57 + v * lerp(0.23, 0.10, u))) + V((s * 0.05 * v, 0, 0)) for u in (0, 0.33, 0.66, 1)] for v in (0, 0.5, 1)]
        f.add("Body", S.grid(f"collar{s}", P, m["cloak"]))
        f.add("Body", S.sweep(f"collarrim{s}", P[-1], [0.008] * 4, m["trim"], seg=4, sub=2))


def x_fallen(f, o, m, face):
    f.arm(1, spear(o["hand_r"], o["axis_r"], m, jag=True))
    f.arm(-1, chain([V(o["hand_l"]) + V((0, 0, -0.03)), V(o["hand_l"]) + V((-0.03, -0.02, -0.2)), V(o["hand_l"]) + V((0.02, -0.01, -0.42))], 0.026, m["steel"], 0.008, 12))
    for k in range(3):  # göğüste kor gibi yanan çatlak
        f.add("Body", S.sweep(f"crack{k}", [(-0.07 + 0.05 * k, -0.186, 1.48), (-0.03 + 0.035 * k, -0.192, 1.42), (-0.05 + 0.05 * k, -0.172, 1.35)], [0.003, 0.007, 0.002], m["glow"], seg=4, sub=2))


UNITS = {
    "uriel": dict(seed=201, wings=2, span=0.98, head="short", hair=(0.90, 0.36, 0.08), armor=(0.92, 0.55, 0.18), trim=(0.98, 0.80, 0.36), robe=(0.98, 0.86, 0.62),
                  cloak=(0.78, 0.16, 0.05), wing=(1.0, 0.93, 0.74), wing_tip=(0.98, 0.34, 0.06), wing_cover=(1.0, 0.72, 0.30), halo="blaze", glow=(1.0, 0.50, 0.10), eye=(1.0, 0.62, 0.15),
                  lower="armor", tabard=True, hand_r=(0.40, -0.30, 1.20), hand_l=(-0.36, -0.30, 1.20), open_l=((-0.1, -1, 0.15), (0, 0, 1)), extra=x_uriel),
    "sentinel": dict(seed=211, helm="closed", halo="double", tabard=True, span=0.9, lift=0.52, fold=0.35, robe=(0.13, 0.22, 0.42), armor=(0.62, 0.74, 0.90), trim=(0.88, 0.80, 0.52), cloak=(0.14, 0.24, 0.62),
                     glow=(0.45, 0.78, 1.0), wing=(0.92, 0.96, 1.0), wing_tip=(0.36, 0.50, 0.86), lower="armor", paul_size=1.25, pauldrons=3, broad=1.12, thick=1.12,
                     hand_l=(-0.33, -0.30, 1.10), hand_r=(0.40, -0.24, 1.14), extra=x_sentinel),
    "fallen": dict(seed=221, hood=True, deep=0.6, halo="broken", wing=(0.34, 0.27, 0.36), wing_tip=(0.52, 0.08, 0.12), wing_cover=(0.24, 0.19, 0.27), eye=(1.0, 0.24, 0.08), glow=(1.0, 0.26, 0.08),
                   whites=False, armor=(0.42, 0.34, 0.40), trim=(0.55, 0.36, 0.30), steel=(0.55, 0.50, 0.54), robe=(0.30, 0.20, 0.27), cloak=(0.44, 0.08, 0.16), skin=(0.70, 0.60, 0.62), hair=(0.12, 0.09, 0.10),
                   lower="armor", tatter=6, cape_ragged=0.24, cape_trim=False, spikes=2, face=dict(gaunt=1.0), slant=-0.03, extra=x_fallen),
    "angel_guard": dict(seed=101, helm="open", lower="skirt", cloak=(0.82, 0.62, 0.22), cape_hem=0.55, cape_flare=0.75, span=0.92, lift=0.56, fold=0.15, sleeve="short", extra=x_guard),
    "angel_archer": dict(seed=111, robe=(0.66, 0.82, 0.92), hair=(0.80, 0.52, 0.24), cloak=(0.40, 0.62, 0.80), cape=False, lower="tunic", skirt=0.30, chest="cuirass", armor=(0.72, 0.50, 0.30), muscle=0.35,
                         pauldrons=3, paul_side=-1, span=0.98, lift=0.70, glow=(0.62, 0.92, 1.0), wing_tip=(0.42, 0.66, 0.88), hand_l=(-0.37, -0.32, 1.18), hand_r=(0.36, -0.16, 1.04), axis_r=(0.1, -0.75, 0.55), hair_len=0.30,
                         extra=x_archer),
    "seraph": dict(seed=121, wings=3, span=0.92, robe=(1.0, 0.88, 0.66), chest="robe", pauldrons=0, wide=0.6, wing=(1.0, 0.90, 0.62), wing_tip=(0.96, 0.38, 0.10), wing_cover=(1.0, 0.78, 0.40), halo="rays",
                   glow=(1.0, 0.62, 0.18), eye=(1.0, 0.66, 0.2), hair=(0.95, 0.62, 0.26), hair_len=0.34, hand_r=(0.39, -0.28, 1.18), brace=True, extra=x_seraph),
    "michael": dict(seed=131, helm="open", halo="rays", cloak=(0.78, 0.10, 0.07), armor=(0.95, 0.74, 0.32), trim=(1.0, 0.86, 0.48), robe=(0.96, 0.94, 0.88), span=1.12, lift=0.74, lower="skirt", broad=1.08, thick=1.1,
                    pauldrons=3, paul_size=1.15, cape_flare=1.15, hand_r=(0.41, -0.30, 1.22), wing_tip=(0.86, 0.78, 0.58), extra=x_michael),
    "gabriel": dict(seed=141, robe=(0.80, 0.88, 1.0), cloak=(0.22, 0.40, 0.84), chest="robe", pauldrons=0, wide=1.0, brace=False, hair=(0.96, 0.80, 0.44), hair_len=0.55, wave=0.04, span=1.08, lift=0.72, wing_tip=(0.55, 0.70, 0.98),
                    halo="double", hand_r=(0.33, -0.33, 1.28), axis_r=(0.52, -0.52, 0.68), hand_l=(-0.36, -0.26, 1.12), face=dict(jaw=0.36, brow=0.6), extra=x_gabriel),
    "raphael": dict(seed=151, robe=(0.90, 0.94, 0.82), cloak=(0.16, 0.52, 0.28), chest="robe", pauldrons=0, wide=0.7, brace=False, hair=(0.52, 0.32, 0.16), hair_len=0.28, beard=0.13, span=1.02, lift=0.60,
                    wing_tip=(0.52, 0.80, 0.56), glow=(0.45, 1.0, 0.55), hand_l=(-0.32, -0.33, 1.18), open_l=((0.05, -1, 0.1), (0, 0, 1)), extra=x_raphael),
    "azrael": dict(seed=161, robe=(0.17, 0.17, 0.21), hood=True, deep=1.0, cloak=(0.13, 0.13, 0.17), chest="robe", pauldrons=0, wide=1.2, brace=False, trim=(0.62, 0.64, 0.70), skin=(0.80, 0.80, 0.82), whites=False, leather=(0.12, 0.11, 0.13),
                   wing=(0.32, 0.33, 0.40), wing_tip=(0.10, 0.10, 0.14), wing_cover=(0.22, 0.22, 0.28), eye=(0.62, 0.92, 1.0), glow=(0.62, 0.90, 1.0), steel=(0.74, 0.80, 0.88), wood=(0.24, 0.20, 0.20), span=1.12, lift=0.80, tatter=3,
                   ragged=0.16, cape_ragged=0.2, cape_trim=False, face=dict(gaunt=1.6, brow=1.4), brows=False, extra=x_azrael),
    "azazel": dict(seed=171, robe=(0.50, 0.42, 0.62), cloak=(0.36, 0.14, 0.50), chest="robe", pauldrons=2, paul_size=0.95, armor=(0.42, 0.36, 0.50), trim=(0.78, 0.62, 0.86), wide=0.8, hair=(0.17, 0.12, 0.16), hair_len=0.36,
                   beard=0.11, wing=(0.80, 0.74, 0.88), wing_tip=(0.36, 0.18, 0.50), glow=(0.78, 0.38, 1.0), eye=(0.80, 0.45, 1.0), lift=0.60, slant=-0.03, face=dict(gaunt=0.7), hand_l=(-0.34, -0.33, 1.20),
                   open_l=((0, -1, 0.15), (0, 0, 1)), extra=x_azazel),
    "semyaza": dict(seed=181, armor=(0.70, 0.46, 0.24), trim=(0.90, 0.68, 0.34), robe=(0.80, 0.70, 0.54), cloak=(0.46, 0.30, 0.15), lower="skirt", head="short", hair=(0.24, 0.15, 0.09), beard=0.09, wing=(0.94, 0.86, 0.72),
                    wing_tip=(0.50, 0.34, 0.20), glow=(1.0, 0.72, 0.28), skin=(0.78, 0.56, 0.42), hand_l=(-0.38, -0.32, 1.20), hand_r=(0.36, -0.16, 1.04), axis_r=(0.1, -0.75, 0.55), extra=x_semyaza),
    "lucifer": dict(seed=191, robe=(0.17, 0.13, 0.17), armor=(0.24, 0.20, 0.25), trim=(0.94, 0.68, 0.26), steel=(0.4, 0.36, 0.4), cloak=(0.62, 0.05, 0.08), skin=(0.93, 0.82, 0.78), hair=(0.95, 0.90, 0.78), hair_len=0.52,
                    wing=(0.24, 0.20, 0.26), wing_tip=(0.68, 0.07, 0.08), wing_cover=(0.15, 0.13, 0.18), eye=(1.0, 0.28, 0.12), glow=(1.0, 0.36, 0.12), halo="broken", lower="armor", tabard=True, span=1.24, lift=0.86,
                    pauldrons=3, paul_size=1.15, spikes=3, cape_flare=1.2, slant=-0.02, face=dict(jaw=0.36, cheek=1.4, brow=0.8), hand_r=(0.41, -0.30, 1.22), hand_l=(-0.36, -0.32, 1.22),
                    open_l=((-0.05, -1, 0.2), (0, 0, 1)), extra=x_lucifer),
}


HEAD = 1.15


def assemble(key, *recipes):
    o = dict(BASE)
    for r in recipes:
        o.update(r)
    o["key"] = key
    f, m, face = figure(o)
    n = f.pivot["Head"]
    k = o.get("head_size", HEAD)
    f.transform(Matrix.Translation(n + V((0, -0.004, -0.040))) @ Matrix.Scale(k, 4) @ Matrix.Translation(-n), ("Head", "Jaw"))
    f.finish()


def build(key):
    assemble(key, UNITS[key])


if __name__ == "__main__":
    S.run({k: build for k in UNITS})
