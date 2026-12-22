#!/usr/bin/env python3
from pathlib import Path
import sys, zlib
import numpy as np
from PIL import Image

breath_path, look_path, rs_out, bin_out = map(Path, sys.argv[1:5])
W = H = 80
# Filenames are reversed: breath.png contains the 4x2 look sheet;
# look.png contains the horizontal breathing strip.
look_sheet = Image.open(breath_path).convert("RGBA")
breath_sheet = Image.open(look_path).convert("RGBA")
if look_sheet.size != (1344,756) or breath_sheet.size != (1344,756):
    raise SystemExit(f"Unexpected sheet sizes: {look_sheet.size}, {breath_sheet.size}")
breath_boxes = [
    (27,305,172,451),(190,305,335,451),(353,305,499,451),(517,305,662,451),
    (680,305,825,451),(843,305,989,451),(1007,305,1152,451),(1170,305,1315,451)
]
look_boxes = [
    (28,46,327,330),(358,46,657,330),(688,46,987,330),(1017,46,1316,330),
    (28,394,327,678),(358,394,657,678),(688,394,987,678),(1017,394,1316,678)
]
def fit(sheet, box):
    crop=sheet.crop(box)
    crop.thumbnail((W,H),Image.Resampling.NEAREST)
    canvas=Image.new("RGBA",(W,H),(0,0,0,255))
    canvas.alpha_composite(crop,((W-crop.width)//2,(H-crop.height)//2))
    return canvas.convert("RGB")
frames=[fit(breath_sheet,b) for b in breath_boxes]+[fit(look_sheet,b) for b in look_boxes]
contact=Image.new("RGB",(W*4,H*4),(0,0,0))
for i,f in enumerate(frames): contact.paste(f,((i%4)*W,(i//4)*H))
quant=contact.quantize(colors=63,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
qpal=quant.getpalette()[:765]
palette=[(0,0,0)]+[tuple(qpal[i:i+3]) for i in range(0,len(qpal),3)]
palette565=[((r>>3)<<11)|((g>>2)<<5)|(b>>3) for r,g,b in palette]
palette565 += [0] * (256-len(palette565))
offsets=[0]; blob=bytearray()
for f in frames:
    idx=np.asarray(f.quantize(palette=quant,dither=Image.Dither.NONE),dtype=np.uint8)+1
    packed=zlib.compress(idx.tobytes(),9)
    blob.extend(packed); offsets.append(len(blob))
if len(blob)>48*1024:
    raise SystemExit(f"Sprite payload {len(blob)} exceeds 48 KiB app-data budget")
bin_out.parent.mkdir(parents=True,exist_ok=True); rs_out.parent.mkdir(parents=True,exist_ok=True)
bin_out.write_bytes(blob)
rs_out.write_text(chr(10).join([
    '// Zlib-compressed 80x80 indexed sprites: 8 breathing then 8 look.',
    f'pub const DATA: [u8; {len(blob)}] = *include_bytes!("sprites.bin");',
    'pub const FRAME_OFFSETS: [usize; 17] = ['+', '.join(map(str,offsets))+'];',
    'pub const PALETTE: [u16; 256] = ['+', '.join(hex(x) for x in palette565)+'];',
]) + chr(10))
print(f"OK: 16 frames, {W}x{H}, zlib payload {len(blob)} bytes")
