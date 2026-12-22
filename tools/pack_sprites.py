#!/usr/bin/env python3
import base64
import sys
import zlib
from pathlib import Path

src, rs_out, bin_out = map(Path, sys.argv[1:4])
raw = zlib.decompress(base64.b64decode(src.read_text().strip()))
FRAME_BYTES = 64 * 48 // 2
FRAME_COUNT = 16
if len(raw) != FRAME_BYTES * FRAME_COUNT:
    raise SystemExit(f"expected {FRAME_BYTES * FRAME_COUNT} sprite bytes, got {len(raw)}")

palette = [0x0000, 0xF6FE, 0xEF1D, 0xCE3A, 0x9C94, 0x746D, 0x4A6A, 0x0000] + [0x0000] * 8
bin_out.parent.mkdir(parents=True, exist_ok=True)
rs_out.parent.mkdir(parents=True, exist_ok=True)
bin_out.write_bytes(raw)
rs_out.write_text(
    "// Generated 16-frame seated Mokki atlas: 8 idle + 8 look-around frames.\n"
    f"pub const DATA: [u8; {len(raw)}] = *include_bytes!(\"sprites.bin\");\n"
    "pub const PALETTE: [u16; 16] = [" + ",".join(hex(x) for x in palette) + "];\n"
)
print(f"packed {FRAME_COUNT} seated Mokki frames ({len(raw)} bytes)")
