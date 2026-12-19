#!/usr/bin/env python3
"""Fragman kurgusu: Blender çekimleri (trailer/blender/*) + oyun içi kayıtlar
(trailer/rec/*) + ara yazılar + oyunun kendi müziği ve sesleri.

    python3 trailer/build.py      -> trailer/out/eternal-war-trailer.mp4

Kayıtlar için bkz. trailer/README.md."""

import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.join(HERE, "out")
TMP = os.path.join(OUT, "parts")
FONT = os.path.join(ROOT, "assets", "fonts", "NotoSerifDisplay-Black.ttf")
FONT_SANS = os.path.join(ROOT, "assets", "fonts", "NotoSans-Bold.ttf")
SFX = os.path.join(ROOT, "assets", "sfx")
FPS = 30
GOLD = "0xE8C46A"
BONE = "0xEDE3CF"

# (kaynak, klasör, başlangıç sn, süre sn, yazı, kararma girişi, kararma çıkışı)
# kaynak: "bl" Blender (640×360, PS2 için en yakın komşu büyütme), "rec" oyun kaydı
SHOTS = [
    ("bl", "janlon", 0.0, 4.0, "In the beginning, there was Janlon.", 0.8, 0.0),
    ("bl", "meclis", 0.0, 5.0, "Before the Heavenly Throne, two brothers stood divided.", 0.0, 0.0),
    ("bl", "michael", 0.0, 2.5, "Michael, Son of the Heavens...", 0.0, 0.0),
    ("bl", "lucifer", 0.0, 2.5, "and Lucifer, who mocked mankind.", 0.0, 0.0),
    ("bl", "suphe", 0.0, 4.0, "And doubt crept into the hearts of angels.", 0.0, 0.4),
    ("rec", "a", 0.0, 4.0, "Then came war.", 0.3, 0.0),
    ("rec", "c", 0.0, 4.0, "Every blade, every wing, cast upon the dice.", 0.0, 0.0),
    ("rec", "c", 9.5, 3.0, "", 0.0, 0.0),
    ("rec", "b", 10.0, 4.0, "The heavens ran red with blood.", 0.0, 0.3),
    ("bl", "efendiler", 0.0, 6.0, "Seven lords of Hell. One rebellion.", 0.3, 0.0),
    ("bl", "son", 0.0, 5.0, "", 0.0, 0.6),
]
END_CARD = 4.0
VOICE = os.environ.get("EW_VOICE", "bm_george")  # trailer/narrate.py çıktısı; "yok" seslendirmesiz


def run(cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"ffmpeg hatası:\n{' '.join(cmd)}\n{r.stderr[-2000:]}")


def text_file(i, text):
    p = os.path.join(TMP, f"t{i:02d}.txt")
    with open(p, "w") as f:
        f.write(text)
    return p


def caption(i, text, dur, y="h*0.80", size=54, color=GOLD, font=FONT, t0=0.35, t1=None, box=1):
    """Yumuşak beliren, gölgeli yazı."""
    t1 = dur - 0.25 if t1 is None else t1
    a = f"if(lt(t,{t0}),0,if(lt(t,{t0 + 0.4}),(t-{t0})/0.4,if(lt(t,{t1 - 0.3}),1,max(0,({t1}-t)/0.3))))"
    return (f"drawtext=fontfile={font}:textfile={text_file(i, text)}:fontsize={size}:fontcolor={color}"
            f":x=(w-text_w)/2:y={y}:shadowcolor=0x000000CC:shadowx=3:shadowy=3:box={box}:boxcolor=0x0d0806A0:boxborderw=22|40:alpha='{a}'")


def shot(i, src, folder, start, dur, text, fin, fout):
    out = os.path.join(TMP, f"p{i:02d}.mp4")
    n = round(dur * FPS)
    if src == "bl":
        inp = ["-framerate", str(FPS), "-start_number", str(1 + round(start * FPS)),
               "-i", os.path.join(HERE, "blender", folder, "f%04d.png")]
        look = "scale=1920:1080:flags=neighbor,noise=alls=5:allf=t,vignette=PI/5"
    else:
        inp = ["-framerate", str(FPS), "-start_number", str(round(start * FPS)),
               "-i", os.path.join(HERE, "rec", folder, "f%05d.png")]
        look = "scale=1920:1080:flags=lanczos"
    vf = [look, "format=yuv420p"]
    if folder == "son":
        # kapanış: görüntü kararır, ad belirir
        vf.append("eq=brightness='-0.42*min(1,t/2)':eval=frame")
        vf.append(caption(100, "THE BEING ONE", dur, y="h*0.36", size=46, color=BONE, t0=0.8, t1=dur, box=0))
        vf.append(caption(101, "ETERNAL WAR", dur, y="h*0.43", size=120, t0=1.2, t1=dur, box=0))
        vf.append(caption(102, "Choose your side.", dur, y="h*0.62", size=44, color=BONE, font=FONT_SANS, t0=2.4, t1=dur, box=0))
    elif text:
        vf.append(caption(i, text, dur))
    if fin:
        vf.append(f"fade=in:st=0:d={fin}")
    if fout:
        vf.append(f"fade=out:st={dur - fout}:d={fout}")
    run(["ffmpeg", "-y", "-loglevel", "error", *inp, "-frames:v", str(n), "-vf", ",".join(vf),
         "-r", str(FPS), "-c:v", "libx264", "-crf", "16", "-preset", "medium", out])
    return out


def end_card(i):
    out = os.path.join(TMP, f"p{i:02d}.mp4")
    d = END_CARD
    vf = ",".join([
        caption(110, "THE BEING ONE", d, y="h*0.30", size=40, color=BONE, t0=0.0, t1=d, box=0),
        caption(111, "ETERNAL WAR", d, y="h*0.36", size=110, t0=0.0, t1=d, box=0),
        caption(112, "Hex strategy  ·  d6 dice  ·  Heaven or Rebellion", d, y="h*0.56", size=36, color=BONE, font=FONT_SANS, t0=0.4, t1=d, box=0),
        caption(113, "padrosadrian.itch.io/eternal-war", d, y="h*0.66", size=40, font=FONT_SANS, t0=0.8, t1=d, box=0),
        f"fade=out:st={d - 0.6}:d=0.6",
    ])
    run(["ffmpeg", "-y", "-loglevel", "error", "-f", "lavfi", "-i", f"color=c=0x0d0806:s=1920x1080:r={FPS}:d={d}",
         "-vf", vf + ",format=yuv420p", "-c:v", "libx264", "-crf", "16", out])
    return out


def audio(total, marks):
    """Lore bölümünde uğultu (moon), savaştan itibaren oyunun müziği; vuruşlarda sesler."""
    out = os.path.join(TMP, "audio.wav")
    music_at = marks["war"] - 0.6
    inputs = ["-i", f"{SFX}/moon.wav", "-i", f"{SFX}/music.wav"]
    filt = [f"[0]atrim=0:{music_at + 1.5},afade=t=in:d=1.5,afade=t=out:st={music_at - 0.5}:d=2,volume=0.9[drone]",
            f"[1]afade=t=out:st={total - music_at - 2.5}:d=2.5,adelay={int(music_at * 1000)}:all=1[music]"]
    hits = [("hit.wav", marks["michael"], 0.9), ("hit.wav", marks["lucifer"], 0.9), ("defect.wav", marks["suphe"] + 0.3, 1.0),
            ("dice.wav", marks["dice"] + 0.4, 0.9), ("dice2.wav", marks["dice"] + 2.2, 0.8), ("death.wav", marks["fire"] + 0.5, 0.8),
            ("tension.wav", marks["lords"], 1.0), ("day_end.wav", marks["title"] + 1.0, 0.9)]
    labels = []
    for k, (f, at, vol) in enumerate(hits):
        inputs += ["-i", f"{SFX}/{f}"]
        filt.append(f"[{k + 2}]volume={vol},adelay={int(at * 1000)}:all=1[s{k}]")
        labels.append(f"[s{k}]")
    vo = os.path.join(OUT, "vo", f"{VOICE}.wav")
    if VOICE != "yok" and os.path.exists(vo):
        # anlatıcı konuşurken müzik ve sesler kısılır
        inputs += ["-i", vo]
        filt.append(f"[drone][music]{''.join(labels)}amix=inputs={len(labels) + 2}:normalize=0,aformat=sample_rates=48000:channel_layouts=stereo[bed]")
        filt.append(f"[{len(hits) + 2}]aformat=sample_rates=48000:channel_layouts=stereo,volume=1.6,asplit[vo][key]")
        filt.append("[bed][key]sidechaincompress=threshold=0.03:ratio=6:attack=20:release=400[duck]")
        filt.append(f"[duck][vo]amix=inputs=2:normalize=0,atrim=0:{total},loudnorm=I=-14:TP=-1.5,aformat=sample_rates=48000[a]")
    else:
        filt.append(f"[drone][music]{''.join(labels)}amix=inputs={len(labels) + 2}:normalize=0,"
                    f"atrim=0:{total},loudnorm=I=-14:TP=-1.5,aformat=sample_rates=48000[a]")
    run(["ffmpeg", "-y", "-loglevel", "error", *inputs, "-filter_complex", ";".join(filt), "-map", "[a]", out])
    return out


def main():
    os.makedirs(TMP, exist_ok=True)
    parts, marks, t = [], {}, 0.0
    names = {"michael": "michael", "lucifer": "lucifer", "suphe": "suphe", "efendiler": "lords", "son": "title"}
    for i, (src, folder, start, dur, text, fin, fout) in enumerate(SHOTS):
        if src == "rec" and "war" not in marks:
            marks["war"] = t
        if src == "rec" and folder == "c" and "dice" not in marks:
            marks["dice"] = t
        if src == "rec" and folder == "c" and start > 0:
            marks["fire"] = t
        if folder in names:
            marks[names[folder]] = t
        print(f"{t:5.1f} sn  {folder:9s} {text}")
        parts.append(shot(i, src, folder, start, dur, text, fin, fout))
        t += dur
    parts.append(end_card(len(SHOTS)))
    t += END_CARD
    lst = os.path.join(TMP, "list.txt")
    with open(lst, "w") as f:
        f.writelines(f"file '{p}'\n" for p in parts)
    video = os.path.join(TMP, "video.mp4")
    run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", lst, "-c", "copy", video])
    a = audio(t, marks)
    final = os.path.join(OUT, "eternal-war-trailer.mp4")
    run(["ffmpeg", "-y", "-loglevel", "error", "-i", video, "-i", a, "-c:v", "libx264", "-crf", "20", "-preset", "slow", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k",
         "-shortest", "-movflags", "+faststart", final])
    print(f"yazıldı {final} ({t:.1f} sn)")


main()
