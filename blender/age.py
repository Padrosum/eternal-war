"""İkinci Çağ kıyı kentleri, insan piyadeleri ve Nephilim."""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import angels
import bpy
import lib
import ps2
import tiles
from rigkit import rig

def soldier(key, template, **overrides):
    lib.reset()
    opts = {**angels.BASE, **angels.UNITS[template], **overrides, 'wings': 0, 'key': key}
    root = lib.empty(key)
    body, head, neck, mats = angels.figure(opts)
    halo = head.pop()
    bpy.data.objects.remove(halo, do_unlink=True)
    body += opts['weapons'](mats, opts)
    rig(root, body, head, neck)
    lib.export_glb(os.path.join(lib.MODELS, key + '.glb'), root)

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

soldier('human_guard','angel_guard',cloak=(0.11,0.24,0.35),armor=(0.38,0.29,0.16))
soldier('human_archer','angel_archer',robe=(0.22,0.37,0.21),hair=(0.14,0.09,0.045),hood=True)
soldier('nephilim','fallen',horns=True,hood=False,robe=(0.28,0.12,0.04),armor=(0.32,0.16,0.12),skin=(0.58,0.38,0.23))
for v in range(2):
    citadel(v)
