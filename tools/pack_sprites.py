#!/usr/bin/env python3
"""Pack 16 full-colour Mokki frames extracted from the supplied PNG sheets."""
import base64
import sys
import zlib
from pathlib import Path

src, rs_out, bin_out = map(Path, sys.argv[1:4])
raw = zlib.decompress(base64.b64decode(src.read_text().strip()))
FRAME_WIDTH = 40
FRAME_HEIGHT = 40
FRAME_COUNT = 16
FRAME_BYTES = FRAME_WIDTH * FRAME_HEIGHT // 2
PALETTE_BYTES = 16 * 2
expected = PALETTE_BYTES + FRAME_BYTES * FRAME_COUNT
if len(raw) != expected:
    raise SystemExit(f"expected {expected} packed bytes, got {len(raw)}")

palette_bytes = raw[:PALETTE_BYTES]
palette = [int.from_bytes(palette_bytes[i:i+2], "big") for i in range(0, PALETTE_BYTES, 2)]
frames = raw[PALETTE_BYTES:]
bin_out.parent.mkdir(parents=True, exist_ok=True)
rs_out.parent.mkdir(parents=True, exist_ok=True)
bin_out.write_bytes(frames)
lines = [
    "// Generated from supplied PNGs: 8 breathing frames + 8 head-look frames.",
    f'pub const DATA: [u8; {len(frames)}] = *include_bytes!("sprites.bin");',
    "pub const PALETTE: [u16; 16] = [" + ",".join(hex(x) for x in palette) + "];",
]
rs_out.write_text("\n".join(lines) + "\n")
print(f"packed {FRAME_COUNT} full-colour Mokki frames ({FRAME_WIDTH}x{FRAME_HEIGHT}, {len(frames)} bytes)")
