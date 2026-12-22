#!/usr/bin/env python3
import base64, sys, zlib
from pathlib import Path

src, rs_out, bin_out = map(Path, sys.argv[1:4])
raw = zlib.decompress(base64.b64decode(src.read_text().strip()))
FRAME_WIDTH = 48
FRAME_HEIGHT = 48
FRAME_COUNT = 16
PALETTE_COUNT = 64
PALETTE_BYTES = PALETTE_COUNT * 2
FRAME_BYTES = FRAME_WIDTH * FRAME_HEIGHT
expected = PALETTE_BYTES + FRAME_BYTES * FRAME_COUNT
if len(raw) != expected:
    raise SystemExit(f"expected {expected} packed bytes, got {len(raw)}")

palette = [
    int.from_bytes(raw[i:i + 2], "big")
    for i in range(0, PALETTE_BYTES, 2)
]
frames = raw[PALETTE_BYTES:]
bin_out.parent.mkdir(parents=True, exist_ok=True)
rs_out.parent.mkdir(parents=True, exist_ok=True)
bin_out.write_bytes(frames)
rs_out.write_text(
    "// Generated from the supplied PNG sheets: 8 breathing + 8 look frames.\n"
    f"pub const DATA: [u8; {len(frames)}] = *include_bytes!(\"sprites.bin\");\n"
    "pub const PALETTE: [u16; 64] = ["
    + ",".join(hex(x) for x in palette)
    + "];\n"
)
print(f"packed {FRAME_COUNT} full-colour 48x48 frames with a shared 64-colour RGB565 palette")
