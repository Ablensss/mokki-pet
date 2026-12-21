#!/usr/bin/env python3
from PIL import Image
import sys
from pathlib import Path

src, rs_out, bin_out = map(Path, sys.argv[1:4])
im = Image.open(src).convert("P")
if im.size != (384, 768):
    raise SystemExit(f"expected 384x768 atlas, got {im.size}")
palette = im.getpalette()
rgb = [tuple(palette[i:i+3]) for i in range(0, 48, 3)]
def rgb565(c):
    r, g, b = c
    return ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
colors = [rgb565(c) for c in rgb]
raw = bytearray()
for row in range(16):
    for col in range(6):
        cell = im.crop((col*64, row*48, (col+1)*64, (row+1)*48))
        px = list(cell.getdata())
        for i in range(0, len(px), 2):
            raw.append(((px[i] & 15) << 4) | (px[i+1] & 15))
assert len(raw) == 96 * 1536
# Keep every second frame from each of the six animation sequences.
selected = bytearray()
for seq in range(6):
    for frame in range(8):
        source_frame = seq * 16 + frame * 2
        selected.extend(raw[source_frame * 1536:(source_frame + 1) * 1536])
raw = selected
assert len(raw) == 48 * 1536
bin_out.write_bytes(raw)
rs_out.write_text(
    "// Generated from Mokki Pet: Chocolate optimized 48-frame atlas.\n"
    f"pub const DATA: [u8; {len(raw)}] = *include_bytes!(\"sprites.bin\");\n"
    "pub const PALETTE: [u16; 16] = [" + ",".join(hex(x) for x in colors) + "];\n"
)
print(f"packed {len(raw)} bytes across 48 optimized Chocolate frames")
