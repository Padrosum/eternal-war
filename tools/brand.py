"""Simge ve kurulum görselleri: Michael (altın) ve Lucifer (kor) portreleri
çaprazlama ikiye bölünmüş, demir çerçeveli. Çıktı brand/ ve packaging/."""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
UI = ROOT / "assets/ui"
COAL = (24, 16, 12)
GOLD = (214, 168, 74)
BLOOD = (150, 30, 22)
FONT = ROOT / "assets/fonts"


def face(name, size):
    im = Image.open(UI / f"portrait_{name}.png").convert("RGBA")
    w, h = im.size
    s = min(w, h)
    im = im.crop(((w - s) // 2, 0, (w - s) // 2 + s, s))
    return im.resize((size, size), Image.NEAREST)


def icon(size):
    out = Image.new("RGBA", (size, size), COAL + (255,))
    m, l = face("michael", size), face("lucifer", size)
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).polygon([(0, 0), (size, 0), (0, size)], fill=255)
    out.alpha_composite(l)
    out.paste(m, (0, 0), Image.composite(m.getchannel("A"), Image.new("L", (size, size), 0), mask))
    d = ImageDraw.Draw(out)
    k = max(2, size // 48)
    d.line([(size, 0), (0, size)], fill=GOLD, width=k)
    d.rectangle([0, 0, size - 1, size - 1], outline=COAL, width=k * 2)
    d.rectangle([k * 2, k * 2, size - 1 - k * 2, size - 1 - k * 2], outline=GOLD, width=max(1, k // 2))
    return out


def font(px):
    for f in sorted(FONT.glob("*")):
        if f.suffix.lower() in (".ttf", ".otf") and "display" in f.name.lower():
            return ImageFont.truetype(str(f), px)
    for f in sorted(FONT.glob("*.[ot]tf")):
        return ImageFont.truetype(str(f), px)
    return ImageFont.load_default()


def wizard(w, h):
    out = Image.new("RGB", (w, h), COAL)
    half = h // 2
    m = face("michael", w).convert("RGB")
    l = face("lucifer", w).convert("RGB")
    out.paste(m.crop((0, 0, w, min(w, half))), (0, 0))
    out.paste(l.crop((0, 0, w, min(w, h - half))), (0, half))
    d = ImageDraw.Draw(out)
    d.line([(0, half), (w, half)], fill=GOLD, width=max(2, w // 60))
    f = font(max(9, w // 12))
    band = w // 3
    d.rectangle([0, h - band, w, h], fill=COAL)
    d.line([(0, h - band), (w, h - band)], fill=GOLD, width=max(1, w // 120))
    for i, (t, c) in enumerate([("THE BEING ONE", GOLD), ("ETERNAL WAR", BLOOD)]):
        tw = d.textlength(t, font=f)
        y = h - band + w // 20 + i * (w // 8)
        d.text(((w - tw) / 2 + 1, y + 1), t, fill=(0, 0, 0), font=f)
        d.text(((w - tw) / 2, y), t, fill=c, font=f)
    return out


(ROOT / "brand").mkdir(exist_ok=True)
for s in (256, 512):
    icon(s).save(ROOT / f"brand/icon-{s}.png")
icon(256).save(ROOT / "packaging/eternal-war.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
wizard(164, 314).save(ROOT / "packaging/wizard.bmp")
wizard(328, 628).save(ROOT / "packaging/wizard-2x.bmp")
icon(55).convert("RGB").save(ROOT / "packaging/wizard-small.bmp")
print("tamam")
