#!/usr/bin/env python3
"""Fragman seslendirmesi: Kokoro-82M (yerel, işlemcide) ile anlatıcı sesi.

    ~/.local/share/kokoro/venv/bin/python trailer/narrate.py [ses]

Ses varsayılan bm_george. Çıktı trailer/out/vo/<ses>.wav (fragman boyu, satırlar
yerinde) ve satır satır vo/<ses>-NN.wav. build.py bu dosyayı müziğin üstüne koyar."""

import os
import subprocess
import sys

import numpy as np
import soundfile as sf
from kokoro_onnx import Kokoro

HERE = os.path.dirname(os.path.abspath(__file__))
KOKORO = os.path.expanduser("~/.local/share/kokoro")
OUT = os.path.join(HERE, "out", "vo")
TOTAL = 48.0
SR = 24000

# (başlangıç sn, en çok süre sn, metin) — sahneler build.py SHOTS ile aynı sırada
LINES = [
    (0.7, 3.2, "In the beginning, there was Janlon."),
    (4.3, 4.5, "Before the Heavenly Throne, two brothers stood divided."),
    (9.1, 2.4, "Michael, Son of the Heavens..."),
    (11.6, 2.4, "and Lucifer, who mocked mankind."),
    (14.4, 3.4, "And doubt crept into the hearts of angels."),
    (18.5, 3.2, "Then came war."),
    (22.3, 3.6, "Every blade, every wing, cast upon the dice."),
    (29.3, 3.6, "The heavens ran red with blood."),
    (33.6, 5.0, "Seven lords of Hell. One rebellion."),
    (40.4, 2.6, "The Being One. Eternal War."),
    (43.4, 2.0, "Choose your side."),
]


def main():
    voice = sys.argv[1] if len(sys.argv) > 1 else "bm_george"
    os.makedirs(OUT, exist_ok=True)
    k = Kokoro(os.path.join(KOKORO, "kokoro-v1.0.int8.onnx"), os.path.join(KOKORO, "voices-v1.0.bin"))
    track = np.zeros(int(TOTAL * SR), dtype=np.float32)
    for i, (at, room, text) in enumerate(LINES):
        speed = 0.88
        while True:
            audio, sr = k.create(text, voice=voice, speed=speed, lang="en-gb" if voice.startswith("b") else "en-us")
            dur = len(audio) / sr
            if dur <= room or speed >= 1.15:
                break
            speed += 0.05
        flag = "" if dur <= room else "  (SIĞMADI)"
        print(f"{at:5.1f} sn  {dur:4.1f}/{room:.1f} sn  hız {speed:.2f}  {text}{flag}")
        sf.write(os.path.join(OUT, f"{voice}-{i:02d}.wav"), audio, sr)
        a = int(at * SR)
        n = min(len(audio), len(track) - a)
        track[a:a + n] += audio[:n]
    raw = os.path.join(OUT, f"{voice}-raw.wav")
    sf.write(raw, track, SR)
    # tok anlatıcı: %6 pes, gövde, hafif salon yankısı
    fx = ("asetrate=24000*0.94,aresample=48000,atempo=1/0.94,"
          "bass=g=4:f=110,equalizer=f=3200:t=q:w=1.2:g=2,"
          "aecho=0.85:0.5:60|120:0.22|0.12,acompressor=threshold=-18dB:ratio=3:attack=5:release=120")
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", raw, "-af", fx, os.path.join(OUT, f"{voice}.wav")], check=True)
    print("yazıldı", os.path.join(OUT, f"{voice}.wav"))


main()
