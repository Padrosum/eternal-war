"""Eternal War ses efektleri (Infernal Till'in sentezcisinden).
Müzik, gong ve adımlar Infernal Till'den kopyalanmıştır; bu betik
yalnız savaşa özgü sesleri üretir. Üçüncü parti örnek yok; yalnız stdlib
(wave, math, random). Çıktı: assets/sfx/*.wav, 22 050 Hz mono 16 bit.

Adrian Padros, Ablası için canını bile verir.
"""

import math
import os
import random
import struct
import wave

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "sfx")
RATE = 22050
TAU = 2 * math.pi


def write(name, samples, peak=0.85):
    os.makedirs(OUT, exist_ok=True)
    top = max((abs(x) for x in samples), default=1.0) or 1.0
    path = os.path.join(OUT, name)
    with wave.open(path, "w") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(RATE)
        frames = bytearray()
        for s in samples:
            frames += struct.pack("<h", int(max(-1.0, min(1.0, s / top * peak)) * 32767))
        handle.writeframes(frames)
    print(f"{name:20s} {len(samples) / RATE:5.2f} sn")


def blank(seconds):
    return [0.0] * int(RATE * seconds)


def add(out, at, src, gain=1.0):
    s0 = int(at * RATE)
    for k, v in enumerate(src):
        if 0 <= s0 + k < len(out):
            out[s0 + k] += v * gain


def lowpass(src, k):
    out, y = [], 0.0
    for x in src:
        y += k * (x - y)
        out.append(y)
    return out


def highpass(src, k):
    low = lowpass(src, k)
    return [a - b for a, b in zip(src, low)]


def noise(n, rng):
    return [rng.uniform(-1, 1) for _ in range(n)]


def env(n, attack, decay):
    a = max(1, int(attack * RATE))
    return [min(1.0, k / a) * math.exp(-k / (decay * RATE)) for k in range(n)]


def tone(freq, seconds, decay, harmonics=((1, 1.0),), bend=0.0):
    n = int(seconds * RATE)
    e = env(n, 0.002, decay)
    out = []
    ph = 0.0
    for k in range(n):
        f = freq * (1 + bend * k / n)
        ph += TAU * f / RATE
        out.append(e[k] * sum(g * math.sin(ph * h) for h, g in harmonics))
    return out


def click(rng, pitch):
    n = int(0.03 * RATE)
    src = highpass(noise(n, rng), 0.3)
    e = env(n, 0.0005, 0.006)
    ring = tone(pitch, 0.03, 0.01, ((1, 0.4), (2.7, 0.2)))
    return [a * b + c for a, b, c in zip(src, e, ring)]


def dice(rng):
    """Zarlar mermer tepsiye düşer, sekip yuvarlanır, durur."""
    out = blank(1.0)
    t = 0.0
    gap = 0.11
    for k in range(14):
        add(out, t, click(rng, rng.uniform(1800, 3200)), 1.0 - k * 0.05)
        if rng.random() < 0.5:
            add(out, t + 0.012, click(rng, rng.uniform(1500, 2800)), 0.6 - k * 0.03)
        t += gap * rng.uniform(0.7, 1.2)
        gap *= 0.86
    return out


def hit(rng):
    """Kılıç darbesi: metal çınlaması ve tok bir gümleme."""
    out = blank(0.6)
    add(out, 0, tone(70, 0.3, 0.08, ((1, 1.0), (1.5, 0.4)), bend=-0.4), 1.0)
    add(out, 0, [a * b for a, b in zip(highpass(noise(int(0.25 * RATE), rng), 0.2), env(int(0.25 * RATE), 0.001, 0.04))], 0.6)
    add(out, 0.01, tone(1240, 0.5, 0.15, ((1, 0.6), (2.76, 0.35), (5.4, 0.15))), 0.45)
    return out


def block(rng):
    """Kalkan engeli: daha yumuşak, kalın bir çan."""
    out = blank(0.5)
    add(out, 0, tone(420, 0.5, 0.12, ((1, 0.7), (2.3, 0.3), (3.9, 0.1))), 0.8)
    add(out, 0, [a * b for a, b in zip(lowpass(noise(int(0.1 * RATE), rng), 0.2), env(int(0.1 * RATE), 0.001, 0.02))], 0.5)
    return out


def death(rng):
    """Düşen birlik: inen bir inilti ve yankı."""
    out = blank(1.4)
    add(out, 0, tone(330, 1.2, 0.5, ((1, 0.6), (1.5, 0.3), (2.01, 0.2)), bend=-0.55), 0.8)
    add(out, 0.05, [a * b for a, b in zip(lowpass(noise(int(1.0 * RATE), rng), 0.05), env(int(1.0 * RATE), 0.1, 0.35))], 0.7)
    return out


def defect(rng):
    """İhanet: uyumsuz org akoru, aşağı kayar."""
    out = blank(2.2)
    for f in (110, 155.6, 233.1, 311.1):
        add(out, 0, tone(f, 2.0, 0.9, ((1, 0.5), (2, 0.25), (3, 0.12)), bend=-0.06), 0.35)
    return out


def select(rng):
    out = blank(0.2)
    add(out, 0, tone(880, 0.15, 0.04, ((1, 0.6), (2, 0.2))), 0.6)
    add(out, 0.04, tone(1320, 0.15, 0.05, ((1, 0.5),)), 0.4)
    return out


def main():
    rng = random.Random(11)
    write("dice.wav", dice(rng))
    write("dice2.wav", dice(rng))
    write("hit.wav", hit(rng))
    write("block.wav", block(rng))
    write("death.wav", death(rng))
    write("defect.wav", defect(rng))
    write("select.wav", select(rng))


if __name__ == "__main__":
    main()
