#!/usr/bin/env python3
"""Packs Twemoji 72x72 PNGs as 32x32 color emoji for gh0st-ui."""
import io
import os
import struct
import sys
from PIL import Image


def main():
    src, out = sys.argv[1], sys.argv[2]
    files = sorted(
        (int(f[:-4], 16), f)
        for f in os.listdir(src)
        if f.endswith(".png") and "-" not in f[:-4]
    )
    blobs = []
    for cp, f in files:
        im = Image.open(os.path.join(src, f)).convert("RGBA")
        im = im.resize((32, 32), Image.Resampling.LANCZOS)
        buf = io.BytesIO()
        im.save(buf, format="PNG", optimize=True)
        blobs.append((cp, buf.getvalue()))
    offset = 12 + len(blobs) * 12
    table, data = bytearray(), bytearray()
    for cp, blob in blobs:
        table += struct.pack("<III", cp, offset, len(blob))
        data += blob
        offset += len(blob)
    with open(out, "wb") as fh:
        fh.write(b"GH0STEMJ")
        fh.write(struct.pack("<I", len(blobs)))
        fh.write(table)
        fh.write(data)
    print(f"wrote {out}: {len(blobs)} emoji, {os.path.getsize(out)} bytes")


if __name__ == "__main__":
    main()
