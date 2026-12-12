#!/usr/bin/env python3
"""Convert WOFF 1.0 files to TTF/OTF (pure Python, standard library only).

Used to produce the PDF report fonts in backend/assets/fonts/ from the @fontsource
packages (Typst cannot read WOFF). Usage: woff2ttf.py input.woff output.ttf
"""
import struct
import sys
import zlib


def convert(data: bytes) -> bytes:
    signature, flavor, _length, num_tables = struct.unpack(">4sIIH", data[:14])
    if signature != b"wOFF":
        raise ValueError("not a WOFF 1.0 file")
    tables = []
    for i in range(num_tables):
        tag, offset, comp_len, orig_len, checksum = struct.unpack(">4sIIII", data[44 + i * 20 : 64 + i * 20])
        raw = data[offset : offset + comp_len]
        table = zlib.decompress(raw) if comp_len < orig_len else raw
        if len(table) != orig_len:
            raise ValueError(f"table {tag!r}: bad length")
        tables.append((tag, checksum, table))
    tables.sort(key=lambda t: t[0])
    entry_selector = max(i for i in range(16) if 2**i <= num_tables)
    search_range = 2**entry_selector * 16
    header = struct.pack(">IHHHH", flavor, num_tables, search_range, entry_selector, num_tables * 16 - search_range)
    offset = 12 + 16 * num_tables
    directory, body = b"", b""
    for tag, checksum, table in tables:
        directory += struct.pack(">4sIII", tag, checksum, offset + len(body), len(table))
        body += table + b"\0" * (-len(table) % 4)
    return header + directory + body


if __name__ == "__main__":
    with open(sys.argv[1], "rb") as f:
        out = convert(f.read())
    with open(sys.argv[2], "wb") as f:
        f.write(out)
