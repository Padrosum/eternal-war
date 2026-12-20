"""Arayüz görselleri (Infernal Till'in `tools/ui.py`'sinden, aynı "kömür defteri"
dili): renders/ui/ portre çekimlerinden ve prosedürel dokulardan assets/ui/
altına PS2 görünümlü PNG'ler.

    blender -b -P blender/ui.py   # önce ham çekimler
    python3 tools/ui.py

Çıktılar küçük tutulur; oyunda en yakın komşu örnekleyiciyle büyütülür.
"""

import math
import os
import random

from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RAW = os.path.join(ROOT, "renders", "ui")
OUT = os.path.join(ROOT, "assets", "ui")
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]

COAL = (29, 18, 13)
BONE = (236, 220, 188)
INK = (42, 23, 16)


def dither(img):
    """5 bit renk + Bayer; alfa yarı saydamlık yerine kesik (PS2 alfa testi)."""
    img = img.convert("RGBA")
    px = img.load()
    for y in range(img.height):
        for x in range(img.width):
            r, g, b, a = px[x, y]
            d = BAYER[y % 4][x % 4] / 16 - 0.5
            q = tuple(max(0, min(255, round(c / 255 * 31 + d) * 255 // 31)) for c in (r, g, b))
            px[x, y] = (*q, 255 if a > 28 + d * 24 else 0)
    return img


def noise(w, h, seed, scale):
    rnd = random.Random(seed)
    gw, gh = w // scale + 2, h // scale + 2
    grid = [[rnd.random() for _ in range(gw)] for _ in range(gh)]
    small = Image.new("L", (gw, gh))
    small.putdata([int(v * 255) for row in grid for v in row])
    return small.resize((gw * scale, gh * scale), Image.BICUBIC).crop((0, 0, w, h))


def icon(name, size=64):
    """Yarı saydam cam kömür rengine karışır, sonra kesik alfa: kavanoz
    camı yok olmasın, koyu cam gibi okunsun."""
    img = Image.open(os.path.join(RAW, f"{name}.png")).convert("RGBA").resize((size, size), Image.BOX)
    solid = Image.new("RGBA", img.size, (*COAL, 255))
    solid.alpha_composite(img)
    solid.putalpha(img.getchannel("A").point(lambda a: 255 if a > 10 else 0))
    return dither(solid)


def portrait(kind, size=128, glow_rgb=(120, 38, 12)):
    """Kafa çekimi, akkor ışıklı kömür zemin, demir çerçeve; çerçeve görüntüye gömülü."""
    raw = Image.open(os.path.join(RAW, f"portrait_{kind}.png")).convert("RGBA").resize((size, size), Image.BOX)
    bg = Image.new("RGBA", (size, size), (*COAL, 255))
    glow = Image.new("L", (size, size), 0)
    ImageDraw.Draw(glow).ellipse((-size * 0.2, size * 0.35, size * 1.2, size * 1.6), fill=120)
    glow = glow.filter(ImageFilter.GaussianBlur(size / 6))
    bg = Image.composite(Image.new("RGBA", (size, size), (*glow_rgb, 255)), bg, glow)
    bg.alpha_composite(raw)
    img = dither(bg)
    d = ImageDraw.Draw(img)
    iron, hi, lo = (52, 46, 44, 255), (104, 92, 84, 255), (14, 10, 9, 255)
    for i in range(6):
        c = hi if i == 1 else lo if i in (0, 5) else iron
        d.rectangle((i, i, size - 1 - i, size - 1 - i), outline=c)
    for cx, cy in [(3, 3), (size - 4, 3), (3, size - 4), (size - 4, size - 4)]:
        d.rectangle((cx - 2, cy - 2, cx + 2, cy + 2), fill=hi)
        d.point((cx - 1, cy - 1), fill=(170, 156, 140, 255))
    return img


def plank(w=96, h=64, border=14, seams=True, rivets=True):
    """Kömürleşmiş tahta levha, köşelerde demir perçin; 9 dilim için kenar `border`."""
    grain = noise(w, h * 4, 7, 6).resize((w, h))
    streak = noise(w * 8, h, 11, 3).resize((w, h))
    img = Image.new("RGBA", (w, h))
    px, g, s = img.load(), grain.load(), streak.load()
    for y in range(h):
        for x in range(w):
            v = 0.55 * g[x, y] / 255 + 0.45 * s[x, y] / 255
            r = 30 + v * 34
            px[x, y] = (int(r), int(r * 0.62), int(r * 0.45), 255)
    d = ImageDraw.Draw(img)
    for y in ((h // 3, 2 * h // 3) if seams else ()):  # tahta ekleri
        d.line((0, y, w, y), fill=(12, 7, 5, 255))
        d.line((0, y + 1, w, y + 1), fill=(58, 36, 24, 255))
    d.rectangle((0, 0, w - 1, h - 1), outline=(8, 5, 4, 255))
    d.rectangle((1, 1, w - 2, h - 2), outline=(70, 44, 28, 255))
    for cx, cy in [(6, 6), (w - 7, 6), (6, h - 7), (w - 7, h - 7)] if rivets else []:
        d.ellipse((cx - 3, cy - 3, cx + 3, cy + 3), fill=(40, 36, 34, 255), outline=(10, 8, 8, 255))
        d.point((cx - 1, cy - 1), fill=(150, 136, 120, 255))
    return dither(img)


def parchment(w=192, h=128, seed=3):
    """Yanık kenarlı parşömen: kenarda kahverengi yanık, en dışta kesik siyah."""
    tex = noise(w, h, seed, 5)
    fib = noise(w * 4, h, seed + 1, 2).resize((w, h))
    edge = noise(w, h, seed + 2, 7)
    img = Image.new("RGBA", (w, h))
    px, t, f, e = img.load(), tex.load(), fib.load(), edge.load()
    for y in range(h):
        for x in range(w):
            dist = min(x, y, w - 1 - x, h - 1 - y) + (e[x, y] / 255 - 0.5) * 10
            v = 0.86 + 0.08 * t[x, y] / 255 + 0.06 * f[x, y] / 255
            base = (int(214 * v), int(190 * v), int(146 * v))
            if dist < 2.5:
                px[x, y] = (0, 0, 0, 0)
            elif dist < 5:
                px[x, y] = (24, 12, 6, 255)
            elif dist < 12:
                k = (dist - 5) / 7
                px[x, y] = tuple(int(c * (0.35 + 0.65 * k) + (90, 40, 12)[i] * (1 - k) * 0.4) for i, c in enumerate(base)) + (255,)
            else:
                px[x, y] = (*base, 255)
    return dither(img)


def fuse(w=128, h=8):
    """Sabır fitili: burgulu koyu ip."""
    img = Image.new("RGBA", (w, h))
    px = img.load()
    for y in range(h):
        for x in range(w):
            twist = math.sin((x + y * 1.6) * 0.9) * 0.5 + 0.5
            edge = 1 - abs(y - (h - 1) / 2) / (h / 2)
            v = 0.35 + 0.65 * twist * edge
            px[x, y] = (int(78 * v), int(54 * v), int(36 * v), 255)
    return dither(img)


def ember(size=20):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    c = size / 2
    for r, col in [(c, (180, 40, 8, 255)), (c * 0.7, (255, 120, 20, 255)), (c * 0.35, (255, 230, 150, 255))]:
        d.ellipse((c - r, c - r, c + r - 1, c + r - 1), fill=col)
    return dither(img)


def keycap(size=24):
    """Kemik renkli tuş başlığı; 9 dilim kenarı 6."""
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rectangle((0, 2, size - 1, size - 1), fill=(96, 80, 62, 255))
    d.rectangle((0, 0, size - 1, size - 4), fill=BONE + (255,))
    d.rectangle((0, 0, size - 1, size - 1), outline=(20, 12, 8, 255))
    d.line((2, 1, size - 3, 1), fill=(252, 244, 226, 255))
    return img


HEAVEN = ["uriel", "sentinel", "angel_guard", "angel_archer", "seraph", "michael", "gabriel", "raphael", "azrael", "azazel", "semyaza"]
REBEL = ["fallen", "red_demon", "imp", "hooded", "eye_beast", "lucifer",
         "mammon", "belphegor", "baal", "beelzebub", "asmodeus", "astaroth", "satan"]


def main():
    os.makedirs(OUT, exist_ok=True)
    for k in HEAVEN:
        portrait(k, glow_rgb=(128, 96, 30)).save(os.path.join(OUT, f"portrait_{k}.png"))
    for k in REBEL:
        portrait(k).save(os.path.join(OUT, f"portrait_{k}.png"))
    plank().save(os.path.join(OUT, "plank.png"))
    plank(seams=False).save(os.path.join(OUT, "card.png"))
    plank(48, 24, seams=False, rivets=False).save(os.path.join(OUT, "chip.png"))
    parchment().save(os.path.join(OUT, "parchment.png"))
    keycap().save(os.path.join(OUT, "keycap.png"))
    ember().save(os.path.join(OUT, "ember.png"))
    print("assets/ui:", len(os.listdir(OUT)), "dosya")


if __name__ == "__main__":
    main()
