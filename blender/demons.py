"""İsyanın yaratıkları: kızıl iblis, imp, gölge büyücüsü ve çok gözlü.
Etli gövdeler hacimce kaynaştırılmış tek deridir (sculpt.fuse). Hayvan
başları (beast_head) cehennem efendileriyle ortaktır.

Ayakları orijinde, yüzleri -Y'ye dönük.

Adrian Padros, Ablası için canını bile verir.
"""

import math
import os
import sys

from mathutils import Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import angels as A  # noqa: E402
import sculpt as S  # noqa: E402
from sculpt import TAU, gauss, lerp, smoothstep  # noqa: E402

V = Vector


def fang_row(name, pts, L, m, down=True, r=0.011, big=()):
    """Noktalar boyunca sivri dişler; big indeksleri uzun."""
    out = []
    for k, p in enumerate(pts):
        l = L * (1.9 if k in big else 0.8 + 0.3 * ((k * 7) % 3) / 2)
        p = V(p)
        d = V((0, -0.12, -1 if down else 1)).normalized()
        out.append(S.sweep(f"{name}{k}", [p, p + d * l * 0.5 + V((0, -0.004, 0)), p + d * l], [r * (1.4 if k in big else 1), r * 0.75, 0], m, seg=5, sub=1))
    return out


def shade_body(dark=0.55, top=1.0):
    """Karın açık, sırt ve uçlar koyu."""
    return lambda co, n: (lambda k: (k, k * 0.97, k * 0.97))(lerp(1.08, dark, smoothstep(-0.4, 0.9, n.y)) * top)


def spade_tail(pts, r, skin, tip_m, size=0.07):
    p = [V(q) for q in pts]
    n = len(p)
    out = [S.sweep("tail", p, [r * (1 - 0.75 * k / (n - 1)) for k in range(n)], skin, seg=7, sub=4)]
    d = (p[-1] - p[-2]).normalized()
    s = d.cross(V((0, 1, 0))).normalized()
    out.append(S.sweep("tailtip", [p[-1] - d * 0.01, p[-1] + d * size * 0.35, p[-1] + d * size * 0.8, p[-1] + d * size * 1.9], [0.01, size, size * 0.6, 0], tip_m, seg=4, sub=1, flat=0.3, up=(0, 1, 0)))
    return out


def beast_head(kind, skin, dark, bone, eye, c=(0, -0.03, 1.86), trim=None):
    """Boğa ya da koç başı: (baş parçaları, çene parçaları, menteşe)."""
    c = V(c)
    long = 0.23 if kind == "bull" else 0.21
    w = 1.0 if kind == "bull" else 0.82
    P = lambda x, y, z: c + V((x, y, z))
    skull = S.fuse("bskull", [
        S.orb("a", P(0, 0.02, 0.03), (0.118 * w, 0.125, 0.115), skin, 12, 9),
        S.sweep("b", [P(0, -0.03, 0.035), P(0, -0.13, -0.005), P(0, -long, -0.05)], [0.100 * w, 0.076 * w, 0.066 * w], skin, seg=10, sub=2),
        S.orb("n", P(0, -long - 0.015, -0.055), (0.074 * w, 0.040, 0.046), skin, 10, 7),
        *[S.orb(f"br{s}", P(s * 0.062 * w, -0.092, 0.062), (0.046, 0.040, 0.026), skin, 8, 6) for s in (-1, 1)],
        *[S.orb(f"ck{s}", P(s * 0.075 * w, -0.04, -0.03), (0.045, 0.07, 0.06), skin, 8, 6) for s in (-1, 1)],
    ], skin, voxel=0.013, tris=900, soft=3, tint=lambda co, n: (lambda k: (k, k * 0.95, k * 0.93))(lerp(1.0, 0.5, smoothstep(0.14, 0.27, c.y - co.y))))
    head = [skull]
    for s in (-1, 1):
        e = P(s * 0.077 * w, -0.112, 0.036)
        head.append(S.orb(f"eye{s}", e, (0.021, 0.018, 0.015), eye, 8, 5))
        head.append(S.orb(f"nost{s}", P(s * 0.034 * w, -long - 0.047, -0.046), (0.014, 0.012, 0.010), S.dark(), 6, 5))
        head.append(S.sweep(f"ear{s}", [P(s * 0.105 * w, 0.02, 0.035), P(s * 0.175 * w, 0.03, 0.025), P(s * 0.225 * w, 0.02, -0.02)], [0.020, 0.034, 0.0], skin, seg=6, sub=2, flat=0.45, up=(0, 1, 0)))
        if kind == "bull":
            pts = [P(s * 0.075, 0.0, 0.10), P(s * 0.17, 0.0, 0.125), P(s * 0.265, -0.03, 0.175), P(s * 0.285, -0.07, 0.275), P(s * 0.235, -0.09, 0.355)]
            rad = [0.044, 0.043, 0.034, 0.021, 0.0]
        else:
            pts = [P(s * 0.05, 0.0, 0.10), P(s * 0.11, 0.07, 0.125), P(s * 0.155, 0.125, 0.04), P(s * 0.17, 0.075, -0.055), P(s * 0.18, -0.02, -0.045), P(s * 0.20, -0.045, 0.025), P(s * 0.225, -0.005, 0.055)]
            rad = [0.042, 0.044, 0.040, 0.034, 0.026, 0.016, 0.0]
        head.append(S.sweep(f"bhorn{s}", pts, rad, bone, seg=8, sub=4, tint=lambda q: (lambda k: (k, k * 0.96, k * 0.9))((1.0 - 0.5 * q ** 2) * (1 - 0.25 * (math.sin(q * 60) > 0.3)))))
    for k in range(7):  # alın perçemi
        a = lerp(-1, 1, k / 6)
        head.append(S.sweep(f"tuft{k}", [P(a * 0.055, 0.0, 0.135), P(a * 0.07, -0.07, 0.115), P(a * 0.05, -0.125, 0.055)], [0.022, 0.022, 0], dark, seg=5, sub=2))
    if trim:
        head.append(S.ring("nosering", P(0, -long - 0.050, -0.088), 0.030, 0.006, trim, (0, 1, 0.2), seg=14, sides=5))
    jaw = [S.sweep("jaw", [P(0, -0.02, -0.075), P(0, -0.12, -0.100), P(0, -long + 0.012, -0.108)], [0.056 * w, 0.047 * w, 0.034 * w], skin, seg=9, sub=2, flat=0.62)]
    jaw += fang_row("jt", [P(x * w, -long + 0.018 - 0.004, -0.092) for x in (-0.026, -0.009, 0.009, 0.026)], 0.018, bone, down=False, r=0.007)
    head.append(S.orb("mouthvoid", P(0, -0.11, -0.082), (0.040 * w, 0.085, 0.016), S.dark(), 8, 5))
    if kind == "ram":
        jaw += [S.sweep(f"goatee{k}", [P(x, -long + 0.03, -0.125), P(x * 1.4, -long + 0.02, -0.18), P(x * 0.6, -long + 0.04, -0.235)], [0.015, 0.014, 0], dark, seg=5, sub=2) for k, x in enumerate((-0.016, 0, 0.016))]
    return head, jaw, P(0, 0.0, -0.06)


# ---------------------------------------------------------------- kızıl iblis

def brute_body(skin, k=1.0, abs_=True):
    """Kaslı, öne eğik gövde ve toynaklı ters bacaklar (kaynaşacak parçalar)."""
    b = [S.loft("t", [(0, 0.03, 0.88, 0.19, 0.15), (0, 0.02, 1.02, 0.20, 0.155), (0, 0.0, 1.16, 0.185, 0.145), (0, -0.01, 1.34, 0.27, 0.19), (0, 0.0, 1.50, 0.33, 0.215), (0, 0.02, 1.62, 0.25, 0.18), (0, 0.0, 1.72, 0.12, 0.12)],
                skin, seg=16, sub=2)]
    for s in (-1, 1):
        b.append(S.orb("pec", (s * 0.125, -0.135, 1.475), (0.140, 0.105, 0.100), skin, 10, 8))
        b.append(S.orb("lat", (s * 0.245, 0.03, 1.38), (0.09, 0.13, 0.17), skin, 10, 8))
        b.append(S.sweep("trap", [(s * 0.05, 0.03, 1.76), (s * 0.16, 0.04, 1.69), (s * 0.31, 0.01, 1.60)], [0.075, 0.09, 0.10], skin, seg=8, sub=2))
        if abs_:
            for z in (1.33, 1.235, 1.14):
                b.append(S.orb("ab", (s * 0.058, -0.152, z), (0.050, 0.046, 0.040), skin, 8, 6))
        hip, knee, hock, hoof = V((s * 0.12, 0.02, 0.93)), V((s * 0.215, -0.15, 0.62)), V((s * 0.215, 0.13, 0.32)), V((s * 0.235, -0.01, 0.10))
        b.append(S.sweep("leg", [hip, hip.lerp(knee, 0.5) + V((s * 0.02, 0, 0)), knee, knee.lerp(hock, 0.45) + V((0, 0.02, 0)), hock, hoof], [0.135, 0.135, 0.090, 0.082, 0.052, 0.056], skin, seg=10, sub=2))
    return b


def hooves(m, x=0.235, y=-0.02):
    out = []
    for s in (-1, 1):
        for q in (-1, 1):
            c = V((s * x + q * 0.032, y, 0))
            out.append(S.sweep(f"hoof{s}{q}", [c + V((0, 0.02, 0.13)), c + V((0, 0.0, 0.07)), c + V((q * 0.006, -0.055, 0.0))], [0.036, 0.046, 0.058], m, seg=7, sub=2, flat=0.95))
    return out


def brute_arm(s, grip, d, skin, claw, k=1.0, palm=None):
    sh = V((s * 0.36, 0.0, 1.56))
    g = V(grip)
    wrist = g - V(d).normalized() * 0.075
    el = S.ik(sh, wrist, 0.33, 0.33, (s * 0.8, 0.5, -0.2))
    arm = S.fuse(f"arm{s}", [
        S.orb("delt", sh + V((s * 0.02, 0, 0.0)), (0.125 * k, 0.125 * k, 0.135 * k), skin, 10, 8),
        S.sweep("up", [sh, sh.lerp(el, 0.5) + V((0, -0.015, 0)), el], [0.098 * k, 0.100 * k, 0.062 * k], skin, seg=10, sub=2),
        S.sweep("fo", [el, el.lerp(wrist, 0.35), wrist, g], [0.062 * k, 0.084 * k, 0.050 * k, 0.050 * k], skin, seg=10, sub=2)],
        skin, voxel=0.018, tris=620, tint=shade_body(0.6))
    return [arm] + S.hand(f"hand{s}", g, d, palm or (0, 0.35, -1), skin, claw, size=1.55, curl=0.6, nail=0.055), sh, el, wrist


def build_red_demon(key):
    f = S.Figure(key)
    skin = S.mat("rd-skin", (0.80, 0.17, 0.11), "hide", 11, color2=(0.42, 0.05, 0.05))
    dark = S.mat("rd-dark", (0.17, 0.09, 0.09), "hair", 12, 32)
    wing = S.mat("rd-wing", (0.62, 0.11, 0.08), "hide", 13, color2=(0.32, 0.03, 0.04), double=True)
    bone = S.mat("rd-bone", (0.86, 0.78, 0.60), "bone", 14, 32)
    black = S.mat("rd-black", (0.16, 0.11, 0.11), "bone", 17, 32)
    iron = S.mat("rd-iron", (0.42, 0.41, 0.46), "metal", 15, 32, double=True)
    leather = S.mat("rd-leather", (0.34, 0.20, 0.12), "cloth", 16, 32, double=True)
    eye = S.glow("glow-rd", (1.0, 0.72, 0.12), 1.8)
    ember = S.glow("glow-rdember", (1.0, 0.34, 0.05), 1.5)
    f.add("Body", S.fuse("body", brute_body(skin), skin, voxel=0.016, tris=3000, soft=2, tint=shade_body(0.55)), hooves(black))
    # kürklü peştemal, kemer ve kurukafa toka
    for k in range(22):
        a = k / 22 * TAU
        d = V((math.sin(a), -math.cos(a) * 0.85, 0))
        L = 0.24 + 0.09 * ((k * 5) % 3) / 2 + 0.12 * (abs(math.cos(a)) > 0.8)
        p = d * 0.20 + V((0, 0.02, 1.02))
        f.add("Body", S.sweep(f"fur{k}", [p, p + d * 0.06 + V((0, 0, -L * 0.5)), p + d * 0.055 + V((0, 0, -L))], [0.045, 0.042, 0], dark, seg=5, sub=2, uv=(2, 1)))
    f.add("Body", S.loft("belt", [(0, 0.02, 0.995, 0.215, 0.175), (0, 0.02, 1.01, 0.232, 0.192), (0, 0.02, 1.065, 0.228, 0.188), (0, 0.02, 1.08, 0.205, 0.165)], leather, seg=18, cap=(False, False)))
    f.add("Body", skull((0, -0.195, 1.035), 0.062, bone, ember))
    f.add("Body", S.sweep("strap", [(0.27, 0.12, 1.66), (0.17, -0.17, 1.58), (0.0, -0.235, 1.42), (-0.16, -0.175, 1.22), (-0.21, -0.03, 1.08)], [0.030] * 5, leather, seg=6, sub=3, flat=0.4, up=(0, -1, 0)),
          S.ring("strapring", (0.01, -0.245, 1.43), 0.045, 0.011, iron, (0, 1, -0.25), seg=12))
    f.add("Body", spade_tail([(0, 0.17, 0.98), (0.04, 0.38, 0.78), (0.16, 0.55, 0.50), (0.38, 0.55, 0.36), (0.56, 0.42, 0.48)], 0.055, skin, black))
    for k in range(6):  # sırt dikenleri
        z = 1.08 + 0.115 * k
        f.add("Body", S.sweep(f"spine{k}", [(0, 0.15 + 0.045 * math.sin(k), z), (0, 0.27, z + 0.05)], [0.030, 0], black, seg=5, sub=1))
    for s in (-1, 1):
        parts, sh, el, wr = brute_arm(s, (s * 0.47, -0.36, 1.03), (s * -0.02, -0.75, -0.65), skin, bone)
        f.arm(s, parts)
        a, b = el.lerp(wr, 0.25), el.lerp(wr, 0.9)
        f.arm(s, S.sweep(f"brace{s}", [a, a.lerp(b, 0.5), b], [0.096, 0.080, 0.062], iron, seg=10, sub=2))
        for q in range(3):
            c = a.lerp(b, 0.15 + 0.32 * q)
            f.arm(s, S.sweep(f"bspike{s}{q}", [c + V((s * 0.06, 0.01, 0)), c + V((s * 0.17, 0.04, 0.035))], [0.022, 0], iron, seg=5, sub=1))
        f.pivot["ArmL" if s < 0 else "ArmR"] = sh
        f.wing(s, S.bat_wing(s, (s * 0.10, 0.17, 1.56), skin, wing, span=1.02, lift=0.78, claw=black, tatter=0.10, seed=9 + s))
        f.pivot["WingL" if s < 0 else "WingR"] = V((s * 0.10, 0.17, 1.56))
    f.add("Body", A.pauldron(1, iron, iron, 1.45, 3, 3, at=(0.37, 0.0, 1.60)))
    # baş: öne uzanmış, ağır kaşlı
    face = S.Face((0, -0.12, 1.86), skin, w=0.112, d=0.130, h=0.150, jaw=0.12, brow=2.6, nose=0.8, cheek=2.0, chin=2.4, gaunt=1.2, lips=(0.45, 0.35, 0.35))
    head, jaw, hinge = face.build(eye=eye, lid=0.62)
    f.add("Head", S.sweep("neck", [(0, 0.03, 1.68), (0, -0.04, 1.78), (0, -0.09, 1.85)], [0.125, 0.100, 0.085], skin, seg=10, sub=2), head)
    f.add("Head", A.horns(face, bone, [(0.07, 0.0, 0.03), (0.075, 0.01, 0.07), (0.035, -0.02, 0.12), (-0.03, -0.05, 0.12), (-0.05, -0.05, 0.06)], r=0.046, a=0.85, t=0.23, seg=8))
    for s in (-1, 1):
        e = face.at(s * 1.55, 0.44)
        f.add("Head", S.sweep(f"pear{s}", [e, e + V((s * 0.07, 0.02, 0.03)), e + V((s * 0.17, 0.06, 0.08))], [0.026, 0.032, 0], skin, seg=6, sub=2, flat=0.4, up=(0, 1, 0)))
        f.add("Head", S.sweep(f"browr{s}", [face.at(s * 0.10, 0.42, 0.004), face.at(s * 0.45, 0.36, 0.010), face.at(s * 0.95, 0.31, 0.006)], [0.016, 0.021, 0.004], black, seg=5, sub=2))
        for q in range(2):
            p = face.at(s * (0.25 + 0.3 * q), 0.93, 0)
            f.add("Jaw", S.sweep(f"chinsp{s}{q}", [p, p + V((s * 0.01, -0.03, -0.07 + 0.02 * q))], [0.016, 0], black, seg=5, sub=1))
    f.add("Head", fang_row("tu", [face.at(a, 0.655, 0.002) for a in (-0.42, -0.25, -0.08, 0.08, 0.25, 0.42)], 0.020, bone, big=(1, 4), r=0.008))
    f.add("Jaw", fang_row("tl", [face.at(a, 0.675, 0.002) for a in (-0.5, -0.33, -0.12, 0.12, 0.33, 0.5)], 0.018, bone, down=False, big=(0, 5), r=0.009))
    f.pivot["Jaw"], f.pivot["Head"] = hinge, V((0, -0.03, 1.74))
    f.finish()


def skull(c, r, bone, eye, k=1.0):
    """Küçük kurukafa süsü."""
    c = V(c)
    out = [S.orb("skl", c, (r * 0.82, r * 0.72, r), bone, 9, 7), S.box("sklj", c + V((0, -r * 0.34, -r * 0.92)), (r * 0.85, r * 0.6, r * 0.5), bone, taper=1.2)]
    for s in (-1, 1):
        out.append(S.orb(f"skle{s}", c + V((s * r * 0.33, -r * 0.62, -r * 0.05)), (r * 0.22, r * 0.14, r * 0.25), eye or S.dark(), 6, 5))
    return out


# ---------------------------------------------------------------- imp

def build_imp(key):
    f = S.Figure(key)
    skin = S.mat("imp-skin", (0.92, 0.42, 0.14), "hide", 41, 32, color2=(0.68, 0.14, 0.06))
    wing = S.mat("imp-wing", (0.62, 0.16, 0.10), "hide", 42, 32, double=True)
    black = S.mat("imp-black", (0.20, 0.13, 0.12), "bone", 43, 32)
    tooth = S.mat("imp-tooth", (0.95, 0.90, 0.76), "skin", 44, 16)
    iron = S.mat("imp-iron", (0.48, 0.46, 0.50), "metal", 45, 32)
    eye = S.glow("glow-imp", (1.0, 0.88, 0.18), 1.5)
    y = -0.12
    parts = [S.loft("t", [(0, y + 0.02, 1.05, 0.075, 0.07), (0, y, 1.13, 0.105, 0.10), (0, y - 0.01, 1.20, 0.105, 0.105), (0, y + 0.01, 1.30, 0.115, 0.085), (0, y + 0.02, 1.37, 0.08, 0.06), (0, y + 0.01, 1.42, 0.045, 0.045)], skin, seg=12, sub=2)]
    for s in (-1, 1):  # karnına çekilmiş cılız bacaklar
        kn = V((s * 0.15, y - 0.15, 1.00))
        an = V((s * 0.13, y + 0.03, 0.88))
        parts.append(S.sweep("leg", [(s * 0.06, y, 1.09), kn, an, an + V((s * 0.01, -0.06, -0.05))], [0.055, 0.036, 0.024, 0.026], skin, seg=8, sub=3))
        for q in range(3):
            t = an + V((s * 0.01 + (q - 1) * 0.022, -0.07, -0.055))
            f.add("Body", S.sweep(f"toe{s}{q}", [t, t + V(((q - 1) * 0.02, -0.045, -0.005)), t + V(((q - 1) * 0.028, -0.075, -0.035))], [0.015, 0.012, 0], black, seg=5, sub=1))
        sh = V((s * 0.115, y + 0.01, 1.345))
        g = V((s * 0.27, y - 0.17, 1.16)) if s > 0 else V((s * 0.25, y - 0.20, 1.30))
        d = V((0, -1, -0.1)) if s < 0 else V((0.1, -0.7, 0.2))
        el = S.ik(sh, g - d.normalized() * 0.05, 0.155, 0.155, (s, 0.4, -0.6))
        f.arm(s, S.sweep(f"arm{s}", [sh, el, g - d.normalized() * 0.05, g], [0.036, 0.026, 0.020, 0.022], skin, seg=7, sub=3))
        if s < 0:
            f.arm(s, S.hand("hl", g, d, (0, 0, -1), skin, black, size=0.85, curl=0.7, nail=0.05))
        else:  # yaba
            ax = V((0.22, -0.25, 1)).normalized()
            f.arm(s, S.fist("hr", g, ax, V((0, 1, 0)), skin, r=0.016, size=0.7))
            t = g + ax * 0.42
            f.arm(s, S.sweep("shaft", [g - ax * 0.42, t], [0.011, 0.011], black, seg=6, sub=1))
            u = ax.cross(V((0, 1, 0))).normalized()
            for q in (-1, 0, 1):
                f.arm(s, S.sweep(f"tine{q}", [t, t + u * q * 0.065 + ax * 0.03, t + u * q * 0.062 + ax * 0.17], [0.012, 0.012, 0], iron, seg=5, sub=2))
        f.pivot["ArmL" if s < 0 else "ArmR"] = sh
        f.wing(s, S.bat_wing(s, (s * 0.05, y + 0.09, 1.32), skin, wing, span=0.50, lift=0.66, fingers=4, claw=black, seed=3))
        f.pivot["WingL" if s < 0 else "WingR"] = V((s * 0.05, y + 0.09, 1.32))
    f.add("Body", S.fuse("body", parts, skin, voxel=0.013, tris=1000, tint=shade_body(0.65)))
    f.add("Body", spade_tail([(0, y + 0.07, 1.08), (-0.05, y + 0.24, 0.98), (-0.20, y + 0.32, 0.92), (-0.34, y + 0.26, 1.04), (-0.32, y + 0.22, 1.18)], 0.024, skin, black, 0.045))
    # kocaman kafa: sırıtış, iri göz, yarasa kulak
    c = V((0, y - 0.03, 1.58))

    def bump(d):
        return 1 + 0.10 * gauss(d.z + 0.2, 0.3) * gauss(abs(d.x) - 0.65, 0.3) - 0.06 * gauss(d.z + 0.75, 0.3)

    f.add("Head", S.orb("skull", c, (0.180, 0.155, 0.155), skin, 18, 13, bump=bump, tint=lambda t: (lerp(1, 0.86, t),) * 3))
    f.add("Head", S.sweep("nose", [c + V((0, -0.14, 0.005)), c + V((0, -0.195, -0.005)), c + V((0, -0.245, -0.045))], [0.028, 0.022, 0], skin, seg=6, sub=2))
    for s in (-1, 1):
        e = c + V((s * 0.075, -0.128, 0.030))
        f.add("Head", S.orb(f"eye{s}", e, (0.052, 0.032, 0.056), eye, 10, 7), S.orb(f"pup{s}", e + V((-s * 0.008, -0.029, -0.004)), (0.011, 0.008, 0.032), S.dark(), 6, 5),
              S.sweep(f"browr{s}", [c + V((s * 0.022, -0.158, 0.052)), c + V((s * 0.08, -0.150, 0.098)), c + V((s * 0.15, -0.095, 0.115))], [0.017, 0.022, 0.005], skin, seg=5, sub=2, tint=lambda t: (0.6, 0.5, 0.5)))
        b = c + V((s * 0.155, 0.01, 0.03))
        P = [[b + V((s * u * 0.25, 0.05 * u - 0.03 * math.sin(v * math.pi) * (1 - u), (0.13 * u) + (v - 0.45) * 0.135 * (1 - u) ** 0.7)) for v in (0, 0.25, 0.5, 0.75, 1)] for u in (0, 0.25, 0.5, 0.75, 1)]
        f.add("Head", S.grid(f"ear{s}", P, wing, tint=lambda i, j: (1.25, 1.1, 1.0) if j in (0, 4) else (0.85, 0.8, 0.8)))
        f.add("Head", S.sweep(f"horn{s}", [c + V((s * 0.075, -0.03, 0.135)), c + V((s * 0.10, -0.03, 0.20)), c + V((s * 0.085, -0.06, 0.255))], [0.027, 0.018, 0], black, seg=6, sub=3))
    grin = [c + V((math.sin(a) * 0.150, -math.cos(a) * 0.148, -0.058 + 0.045 * abs(math.sin(a)) ** 1.5)) for a in (-0.95, -0.7, -0.45, -0.2, 0, 0.2, 0.45, 0.7, 0.95)]
    f.add("Head", S.sweep("grin", grin, [0.004] + [0.019] * 7 + [0.004], S.dark(), seg=6, sub=2))
    f.add("Head", fang_row("tu", [p + V((0, -0.012, 0.014)) for p in grin[1:-1]], 0.024, tooth, big=(0, 6), r=0.011))
    f.add("Jaw", S.sweep("chin", [p + V((0, 0.014, -0.032)) for p in grin], [0.006] + [0.024] * 7 + [0.006], skin, seg=7, sub=2),
          fang_row("tl", [(a + b) / 2 + V((0, -0.010, -0.018)) for a, b in zip(grin[1:-2], grin[2:-1])], 0.020, tooth, down=False, r=0.010))
    f.pivot["Jaw"], f.pivot["Head"] = c + V((0, -0.02, -0.03)), V((0, y + 0.01, 1.42))
    f.finish()


# ---------------------------------------------------------------- gölge büyücüsü

def build_hooded(key):
    f = S.Figure(key)
    o = dict(A.BASE, key=key, seed=31)
    robe = S.mat("hd-robe", (0.20, 0.19, 0.27), "cloth", 31, double=True)
    inner = S.mat("hd-inner", (0.13, 0.30, 0.36), "cloth", 33, 32, double=True)
    bone = S.mat("hd-bone", (0.82, 0.78, 0.66), "bone", 32, 32)
    iron = S.mat("hd-iron", (0.45, 0.50, 0.56), "metal", 34, 32, double=True)
    glow = S.glow("glow-hd", (0.25, 0.88, 1.0), 1.7)
    f.add("Body", A.torso(o, robe, grow=0.01, hi=1.6), A.robe(o, robe, None, ragged=0.30, hem=0.16, flare=1.10, folds=8))
    f.add("Body", A.mantle(robe, iron, w=0.30, z=1.36), A.belt(o, iron, glow))
    for k in range(12):  # zemini yalayan duman gibi paçavralar
        a = k * TAU / 12 + 0.2
        d = V((math.sin(a), -math.cos(a), 0))
        s = V((d.y, -d.x, 0))
        f.add("Body", S.sweep(f"wisp{k}", [d * 0.32 + V((0, 0.03, 0.40)), d * 0.40 + V((0, 0.05, 0.17)), d * 0.47 + s * 0.05 + V((0, 0.08, 0.05)), d * (0.58 + 0.06 * (k % 3)) + s * 0.14 + V((0, 0.12, 0.03 + 0.03 * (k % 2)))],
                              [0.05, 0.075, 0.05, 0], robe if k % 3 else inner, seg=5, sub=3, flat=0.3, up=d))
    f.add("Body", [S.sweep(f"stole{s}", [(s * 0.075, 0.02, 1.67), (s * 0.10, -0.205, 1.45), (s * 0.095, -0.215, 1.10), (s * 0.12, -0.265, 0.62), (s * 0.13, -0.30, 0.42)], [0.035, 0.040, 0.040, 0.046, 0.040], inner, seg=5, sub=3, flat=0.2, up=(0, -1, 0)) for s in (-1, 1)])
    for s in (-1, 1):
        for q, z in enumerate((1.34, 1.18, 0.86, 0.68)):
            f.add("Body", S.orb(f"rune{s}{q}", (s * 0.102, lerp(-0.222, -0.262, max(0, (1.1 - z) / 0.5)), z), (0.010, 0.008, 0.024), glow, 5, 4))
    for s in (-1, 1):
        g = V((s * 0.30, -0.36, 1.24 if s > 0 else 1.14))
        d = V((0.0, -0.8, 0.55)) if s > 0 else V((0, -1, 0.05))
        f.arm(s, A.arm(s, g, bone, sleeve=robe, axis=(0, 0, 1), wide=1.5, open_hand=(d, (0, 0.5, 1)), claw=bone, thick=0.62))
        f.pivot["ArmL" if s < 0 else "ArmR"] = V((s * 0.235, 0, 1.525))
    c = V((0.30, -0.40, 1.41))  # gölge küresi ve halkası
    f.arm(1, S.orb("orb", c, 0.055, glow, 10, 7), *[S.sweep(f"orbf{k}", [c + V((math.cos(a), math.sin(a), 0)) * 0.05, c + V((math.cos(a + 0.7) * 0.10, math.sin(a + 0.7) * 0.10, 0.04)), c + V((math.cos(a + 1.5) * 0.09, math.sin(a + 1.5) * 0.09, 0.12))], [0.02, 0.018, 0], inner, seg=5, sub=3) for k, a in enumerate((0, 1.57, 3.14, 4.71))])
    lan = V((-0.30, -0.44, 0.90))  # sol elde fener
    f.arm(-1, A.chain([V((-0.30, -0.42, 1.12)), lan + V((0, 0, 0.11))], 0.014, iron, 0.004, 6), S.orb("lampfire", lan, (0.036, 0.036, 0.055), glow, 7, 6),
          S.lathe("lamptop", [(0, 0.115), (0.02, 0.10), (0.062, 0.065), (0.055, 0.055)], lan, (0, 0, 1), iron, seg=6), S.lathe("lampbot", [(0.055, -0.055), (0.058, -0.072), (0.02, -0.09), (0, -0.10)], lan, (0, 0, 1), iron, seg=6),
          *[S.sweep(f"lampbar{k}", [lan + V((math.cos(a) * 0.052, math.sin(a) * 0.052, -0.06)), lan + V((math.cos(a) * 0.052, math.sin(a) * 0.052, 0.06))], [0.006, 0.006], iron, seg=4, sub=1) for k, a in enumerate(j * TAU / 6 for j in range(6))])
    face = S.Face((0, -0.045, 1.86), S.dark(), w=0.105, d=0.09)
    f.add("Head", A.hood(face, robe, deep=1.4), S.orb("voidface", face.c + V((0, 0.0, 0)), (0.098, 0.098, 0.15), S.dark(), 10, 8))
    for s in (-1, 1):
        e = face.c + V((s * 0.040, -0.098, 0.018))
        f.add("Head", S.sweep(f"eye{s}", [e + V((-s * 0.020, 0, -0.008)), e, e + V((s * 0.026, 0.008, 0.014))], [0.003, 0.012, 0.0], glow, seg=6, sub=2))
    k = Matrix.Translation(V((0, 0, 1.70))) @ Matrix.Scale(1.18, 4) @ Matrix.Translation(-V((0, 0, 1.72)))
    f.pivot["Head"] = V((0, 0, 1.70))
    f.transform(k, ("Head",))
    f.finish()


# ---------------------------------------------------------------- çok gözlü

def build_eye_beast(key):
    f = S.Figure(key)
    hide = S.mat("eb-hide", (0.52, 0.30, 0.56), "hide", 21, color2=(0.26, 0.10, 0.32))
    gum = S.mat("eb-gum", (0.70, 0.26, 0.36), "skin", 22, 32)
    white = S.mat("eb-white", (0.95, 0.90, 0.74), "skin", 23, 16)
    tooth = S.mat("eb-tooth", (0.92, 0.86, 0.68), "bone", 24, 32)
    claw = S.mat("eb-claw", (0.20, 0.14, 0.17), "bone", 25, 32)
    iris = S.glow("glow-eb", (1.0, 0.58, 0.08), 1.4)
    red = S.glow("glow-ebr", (1.0, 0.20, 0.10), 1.4)
    parts = [S.orb("bulk", (0, 0.08, 1.00), (0.55, 0.50, 0.47), hide, 16, 12), S.orb("brow", (0, -0.20, 1.22), (0.40, 0.25, 0.20), hide, 12, 9), S.orb("hump", (0, 0.28, 1.20), (0.40, 0.30, 0.30), hide, 12, 9)]
    for s in (-1, 1):
        parts.append(S.orb("cheek", (s * 0.36, -0.20, 0.88), (0.18, 0.22, 0.22), hide, 10, 8))
        for fy, x in ((-0.16, 0.44), (0.36, 0.42)):  # fil gibi dört bacak
            parts.append(S.sweep("leg", [(s * 0.30, fy * 0.6, 0.78), (s * (x + 0.06), fy, 0.48), (s * x, fy - 0.03, 0.22), (s * (x + 0.02), fy - 0.05, 0.05)], [0.20, 0.165, 0.110, 0.135], hide, seg=10, sub=2))
            for q in range(3):
                c = V((s * (x + 0.02) + (q - 1) * 0.085, fy - 0.15 + 0.02 * abs(q - 1), 0.045))
                f.add("Body", S.sweep(f"claw{s}{fy}{q}", [c + V((0, 0.05, 0.03)), c + V((0, -0.03, 0.01)), c + V(((q - 1) * 0.02, -0.09, -0.04))], [0.045, 0.036, 0], claw, seg=6, sub=2))
    f.add("Body", S.fuse("body", parts, hide, voxel=0.030, tris=2600, tint=shade_body(0.6)))
    for k in range(13):  # sırt boyunca dikenler
        a = lerp(-0.95, 0.95, (k % 5) / 4) if k < 5 else lerp(-0.7, 0.7, (k - 5) % 4 / 3) if k < 9 else lerp(-0.5, 0.5, (k - 9) / 3)
        row = 0 if k < 5 else 1 if k < 9 else 2
        b = V((math.sin(a) * 0.42, 0.12 + 0.18 * row, 1.42 - 0.10 * row - 0.16 * a * a))
        d = V((math.sin(a) * 0.5, 0.35 + 0.3 * row, 1)).normalized()
        f.add("Body", S.sweep(f"spk{k}", [b - d * 0.04, b + d * 0.11, b + d * 0.27 + V((0, 0.06, 0))], [0.052, 0.034, 0], claw, seg=6, sub=2))
    for s in (-1, 1):  # öne uzanan iki cılız pençe
        sh, g = V((s * 0.45, -0.18, 1.02)), V((s * 0.47, -0.62, 0.74))
        d = V((-s * 0.25, -0.7, -0.4))
        el = S.ik(sh, g - d.normalized() * 0.06, 0.30, 0.30, (s, 0.0, 0.7))
        f.arm(s, S.sweep(f"arm{s}", [sh, el, g - d.normalized() * 0.06, g], [0.080, 0.056, 0.038, 0.036], hide, seg=8, sub=3), S.hand(f"h{s}", g, d, (0, 0.3, -1), hide, claw, size=1.3, n=3, curl=0.7, nail=0.07))
        f.pivot["ArmL" if s < 0 else "ArmR"] = sh
    # ağız: üst dudak, boşluk, dişler; alt çene ayrı eklem
    A_ = [lerp(-1.05, 1.05, k / 12) for k in range(13)]
    lip = [V((math.sin(a) * 0.40, -0.10 - math.cos(a) * 0.40, 0.93 + 0.05 * math.cos(a * 1.6))) for a in A_]
    f.add("Head", S.orb("mouthvoid", (0, -0.22, 0.83), (0.36, 0.26, 0.12), S.dark(), 14, 8), S.sweep("lip", lip, [0.03] + [0.058] * 11 + [0.03], hide, seg=8, sub=2), S.sweep("gumu", [p + V((0, 0.012, -0.040)) for p in lip], [0.02] + [0.032] * 11 + [0.02], gum, seg=6, sub=1))
    f.add("Head", fang_row("tu", [p + V((0, -0.008, -0.055)) for p in lip[1:-1]], 0.085, tooth, big=(1, 5, 9), r=0.027))
    low = [p + V((0, 0.02, -0.225)) for p in lip]
    f.add("Jaw", S.sweep("jaw", low, [0.05] + [0.088] * 11 + [0.05], hide, seg=9, sub=2), S.sweep("guml", [p + V((0, -0.004, 0.066)) for p in low], [0.02] + [0.032] * 11 + [0.02], gum, seg=6, sub=1),
          fang_row("tl", [(a + b) / 2 + V((0, -0.010, 0.080)) for a, b in zip(low[:-1], low[1:])], 0.075, tooth, down=False, big=(2, 9), r=0.024),
          S.sweep("tongue", [(0, -0.12, 0.78), (0.02, -0.36, 0.80), (0.05, -0.52, 0.76), (0.09, -0.62, 0.62)], [0.09, 0.085, 0.065, 0.02], gum, seg=8, sub=3, flat=0.4))
    f.add("Jaw", S.orb("jawfloor", (0, -0.20, 0.72), (0.34, 0.26, 0.07), gum, 12, 6))

    def eyeball(c, r, d, m=iris, lid=True):
        c, d = V(c), V(d).normalized()
        g = [S.orb("ew", c, r, white, 16, 12), S.orb("ei", c + d * r * 0.72, (r * 0.58, r * 0.58, r * 0.36), m, 10, 6, rot=S.aim(d)), S.orb("ep", c + d * r * 1.02, (r * 0.17, r * 0.40, r * 0.12), S.dark(), 7, 5, rot=S.aim(d))]
        if lid:
            up = V((0, 0.35, 1)).normalized()
            g.append(S.ring("lid", c + d * r * 0.24, r * 1.02, r * 0.24, hide, d, seg=20, sides=7))
            g.append(S.orb("lidtop", c + up * r * 0.42 - d * r * 0.06, (r * 1.08, r * 1.02, r * 0.72), hide, 10, 7))
        return g

    f.add("Head", eyeball((0, -0.43, 1.17), 0.150, (0, -1, 0.02)))
    for s in (-1, 1):
        for c, r, m in (((s * 0.245, -0.38, 1.10), 0.075, iris), ((s * 0.215, -0.36, 1.30), 0.068, iris), ((s * 0.385, -0.28, 1.18), 0.058, red), ((s * 0.375, -0.24, 1.02), 0.042, red)):
            f.add("Head", eyeball(c, r, (s * 0.35, -1, 0.05), m))
        for q, (x, h, b) in enumerate(((0.12, 1.72, 0.05), (0.30, 1.60, 0.20))):  # saplı gözler
            top = V((s * (x + 0.10), -0.14 - 0.06 * q, h))
            f.add("Head", S.sweep(f"stalk{s}{q}", [(s * x * 0.8, 0.02, 1.36), (s * (x + b), 0.02, lerp(1.36, h, 0.5)), top], [0.055, 0.032, 0.036], hide, seg=7, sub=3), eyeball(top, 0.052, (s * 0.2, -1, 0), red if q else iris))
    f.pivot["Head"], f.pivot["Jaw"] = V((0, 0.05, 1.02)), V((0, -0.02, 0.86))
    f.finish()


BUILDERS = {"red_demon": build_red_demon, "eye_beast": build_eye_beast, "hooded": build_hooded, "imp": build_imp}

if __name__ == "__main__":
    S.run(BUILDERS)
