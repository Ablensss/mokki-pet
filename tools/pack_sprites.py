#!/usr/bin/env python3
from pathlib import Path
import sys
import numpy as np
from PIL import Image

breath_path, look_path, rs_out, bin_out = map(Path, sys.argv[1:5])
W = H = 128
breath = Image.open(breath_path).convert("RGBA")
look = Image.open(look_path).convert("RGBA")
if breath.size != (1344, 756) or look.size != (1344, 756):
    raise SystemExit(f"Unexpected sprite sheet sizes: {breath.size}, {look.size}")
breath_x = [24, 187, 350, 514, 677, 840, 1004, 1167]
breath_boxes = [(x + 3, 305, x + 148, 451) for x in breath_x]
look_boxes = [
    (28, 46, 327, 330), (358, 46, 657, 330),
    (688, 46, 987, 330), (1017, 46, 1316, 330),
    (28, 394, 327, 678), (358, 394, 657, 678),
    (688, 394, 987, 678), (1017, 394, 1316, 678),
]
frames = []
for sheet, boxes in ((breath, breath_boxes), (look, look_boxes)):
    for box in boxes:
        crop = sheet.crop(box)
        crop.thumbnail((W, H), Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (W, H), (0, 0, 0, 255))
        canvas.alpha_composite(crop, ((W - crop.width)//2, (H - crop.height)//2))
        frames.append(canvas.convert("RGB"))
contact = Image.new("RGB", (W * 4, H * 4), (0, 0, 0))
for i, frame in enumerate(frames):
    contact.paste(frame, ((i % 4) * W, (i // 4) * H))
quant = contact.quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
qpal = quant.getpalette()[:765]
palette_rgb = [(0, 0, 0)] + [tuple(qpal[i:i+3]) for i in range(0, 765, 3)]
palette565 = [((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3) for r,g,b in palette_rgb]
encoded_frames = []
for frame in frames:
    idx = np.asarray(frame.quantize(palette=quant, dither=Image.Dither.NONE), dtype=np.uint8) + 1
    out = bytearray()
    for y in range(H):
        row = idx[y]
        x = 0
        while x < W:
            colour = int(row[x])
            end = x + 1
            while end < W and int(row[end]) == colour and end - x < 255:
                end += 1
            out.extend((end - x, colour))
            x = end
    encoded_frames.append(bytes(out))
offsets = [0]
blob = bytearray()
for f in encoded_frames:
    blob.extend(f)
    offsets.append(len(blob))
bin_out.parent.mkdir(parents=True, exist_ok=True)
rs_out.parent.mkdir(parents=True, exist_ok=True)
bin_out.write_bytes(blob)
rs_out.write_text(
    "// Generated from original PNG sheets: 16 RLE frames, 128x128, RGB565.\n"
    f"pub const DATA: [u8; {len(blob)}] = *include_bytes!(\"sprites.bin\");\n"
    "pub const FRAME_OFFSETS: [usize; 17] = [" + ",".join(str(x) for x in offsets) + "];\n"
    "pub const PALETTE: [u16; 256] = [" + ",".join(hex(x) for x in palette565) + "];\n"
)
print(f"packed {len(frames)} original PNG frames as {len(blob)} bytes of RLE")
