#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Checks for OST Sans (TASK-0727), with the standard library only.

- The shipped files are the ones build_ost_sans.py made (tools/fonts/ost-sans.sha256),
  and the upstream inputs are the pinned Selawik 1.01 files.
- Regular, Bold, Semilight and Light keep Selawik's advance widths byte for byte
  (their hmtx tables are upstream's but for .notdef's side bearing), every
  file keeps Selawik's outlines but for .notdef and two bounding boxes, and
  no shipped name says "Selawik" outside the copyright and licence notices.
- A glyph made of other glyphs has a bounding box around all of them, and every
  glyph's box begins at its side bearing: a renderer moves the glyph by the
  difference, so Selawik's low quotation mark stood on the word before it.
- .notdef, the missing-glyph shape, is a visible hollow box in every file
  (Selawik's is empty: a blank where web pages fall back to it, TASK-0975),
  with Selawik's advance width.
- OST Sans Semibold's widths over the app's sampled strings match Segoe UI's as
  Teams desktop 26334 lays them out (testdata/segoe-ui-widths.json, TASK-0724):
  total within 0.5 %, mean per-string difference under 0.6 px at 12, 14 and 16 px.
  Regular is held to the same bounds. (Widths are advance sums: Qt's layout,
  kerning included, was measured within 0.1-0.4 px of them.)

    python3 -m unittest tools/fonts/test_ost_sans.py
"""

from __future__ import annotations

import hashlib
import json
import struct
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FONTS = ROOT / "desktop" / "assets" / "fonts"
UPSTREAM = ROOT / "tools" / "fonts" / "upstream"
PAIRS = {
    "OSTSans-Regular.ttf": "selawk.ttf",
    "OSTSans-Semibold.ttf": "selawksb.ttf",
    "OSTSans-Bold.ttf": "selawkb.ttf",
    "OSTSans-Semilight.ttf": "selawksl.ttf",
    "OSTSans-Light.ttf": "selawkl.ttf",
}
# The low quotation mark and the ellipsis: Selawik's boxes cover one of their parts.
CORRECTED = (0x201E, 0x2026)


def tables(data: bytes) -> dict[str, bytes]:
    count = struct.unpack(">H", data[4:6])[0]
    out = {}
    for i in range(count):
        tag, _checksum, offset, length = struct.unpack(">4sLLL", data[12 + 16 * i : 28 + 16 * i])
        out[tag.decode("latin-1")] = data[offset : offset + length]
    return out


def advances(t: dict[str, bytes]) -> list[int]:
    count = struct.unpack(">H", t["hhea"][34:36])[0]
    return [struct.unpack(">H", t["hmtx"][4 * i : 4 * i + 2])[0] for i in range(count)]


def glyphs(t: dict[str, bytes]) -> list[bytes]:
    """Each glyph's outline data, by glyph id (trailing padding dropped)."""
    count = struct.unpack(">H", t["maxp"][4:6])[0]
    long_loca = struct.unpack(">h", t["head"][50:52])[0] == 1
    if long_loca:
        loca = struct.unpack(f">{count + 1}L", t["loca"][: 4 * (count + 1)])
    else:
        loca = [2 * v for v in struct.unpack(f">{count + 1}H", t["loca"][: 2 * (count + 1)])]
    return [t["glyf"][loca[i] : loca[i + 1]].rstrip(b"\0") for i in range(count)]


def cmap(t: dict[str, bytes]) -> dict[int, int]:
    """The Windows Unicode BMP subtable (format 4): code point -> glyph id."""
    data = t["cmap"]
    n = struct.unpack(">H", data[2:4])[0]
    for i in range(n):
        platform, encoding, offset = struct.unpack(">HHL", data[4 + 8 * i : 12 + 8 * i])
        if (platform, encoding) == (3, 1) and struct.unpack(">H", data[offset : offset + 2])[0] == 4:
            sub = data[offset:]
            segs = struct.unpack(">H", sub[6:8])[0] // 2
            ends = struct.unpack(f">{segs}H", sub[14 : 14 + 2 * segs])
            base = 16 + 2 * segs
            starts = struct.unpack(f">{segs}H", sub[base : base + 2 * segs])
            deltas = struct.unpack(f">{segs}h", sub[base + 2 * segs : base + 4 * segs])
            ro_at = base + 4 * segs
            ranges = struct.unpack(f">{segs}H", sub[ro_at : ro_at + 2 * segs])
            out = {}
            for s in range(segs):
                for c in range(starts[s], ends[s] + 1):
                    if c == 0xFFFF:
                        continue
                    if ranges[s] == 0:
                        g = (c + deltas[s]) & 0xFFFF
                    else:
                        at = ro_at + 2 * s + ranges[s] + 2 * (c - starts[s])
                        g = struct.unpack(">H", sub[at : at + 2])[0]
                        g = (g + deltas[s]) & 0xFFFF if g else 0
                    out[c] = g
            return out
    raise AssertionError("no (3, 1) format 4 cmap")


def box(glyph: bytes) -> tuple[int, int, int, int]:
    """The bounding box stored with a glyph: x and y of its two corners."""
    x_min, y_min, x_max, y_max = struct.unpack(">hhhh", glyph[2:10])
    return x_min, y_min, x_max, y_max


def parts(glyph: bytes) -> list[tuple[int, int, int]] | None:
    """The glyphs a composite glyph is made of: (glyph id, x, y) each. None
    when it isn't a composite, or when a part is scaled or placed by points."""
    if not glyph or struct.unpack(">h", glyph[:2])[0] >= 0:
        return None
    glyph += bytes(8)  # glyphs() drops the zeros at the end
    out, at = [], 10
    while True:
        flags, gid = struct.unpack(">HH", glyph[at : at + 4])
        if flags & 0xC8 or not flags & 0x02:
            return None
        words = flags & 0x01
        x, y = struct.unpack(">hh" if words else ">bb", glyph[at + 4 : at + (8 if words else 6)])
        out.append((gid, x, y))
        at += 8 if words else 6
        if not flags & 0x20:
            return out


def wrong_boxes(t: dict[str, bytes]) -> set[int]:
    """The composite glyphs whose stored box isn't the one around their parts."""
    all_glyphs = glyphs(t)
    wrong = set()
    for gid, glyph in enumerate(all_glyphs):
        placed = [(box(all_glyphs[g]), x, y) for g, x, y in parts(glyph) or []]
        if placed:
            whole = (
                min(b[0] + x for b, x, _ in placed),
                min(b[1] + y for b, _, y in placed),
                max(b[2] + x for b, x, _ in placed),
                max(b[3] + y for b, _, y in placed),
            )
            if box(glyph) != whole:
                wrong.add(gid)
    return wrong


def names(t: dict[str, bytes]) -> list[tuple[int, str]]:
    data = t["name"]
    count, string_offset = struct.unpack(">HH", data[2:6])
    out = []
    for i in range(count):
        platform, _enc, _lang, nid, length, offset = struct.unpack(">6H", data[6 + 12 * i : 18 + 12 * i])
        raw = data[string_offset + offset : string_offset + offset + length]
        out.append((nid, raw.decode("utf-16-be") if platform == 3 else raw.decode("mac_roman")))
    return out


def load(path: Path) -> dict[str, bytes]:
    return tables(path.read_bytes())


def outlines(t: dict[str, bytes]) -> list[bytes]:
    """Every glyph but .notdef, without the boxes that build_ost_sans.py corrects."""
    corrected = {cmap(t)[c] for c in CORRECTED}
    return [g[:2] + g[10:] if i in corrected else g for i, g in enumerate(glyphs(t))][1:]


class OstSans(unittest.TestCase):
    def test_shipped_files_are_the_built_ones(self) -> None:
        manifest = (ROOT / "tools" / "fonts" / "ost-sans.sha256").read_text().split("\n")
        expected = dict(line.split("  ")[::-1] for line in manifest if line)
        self.assertEqual(sorted(expected), sorted(PAIRS))
        for name, digest in expected.items():
            self.assertEqual(hashlib.sha256((FONTS / name).read_bytes()).hexdigest(), digest, name)

    def test_upstream_files_are_pinned(self) -> None:
        source = (ROOT / "tools" / "fonts" / "build_ost_sans.py").read_text()
        for upstream in PAIRS.values():
            digest = hashlib.sha256((UPSTREAM / upstream).read_bytes()).hexdigest()
            self.assertIn(f'"{upstream}": "{digest}"', source)

    def test_other_files_keep_selawiks_advances(self) -> None:
        for ours, theirs in PAIRS.items():
            if ours == "OSTSans-Semibold.ttf":
                continue
            a, b = load(FONTS / ours), load(UPSTREAM / theirs)
            self.assertEqual(advances(a), advances(b), ours)
            self.assertEqual(a["hmtx"][4:], b["hmtx"][4:], ours)
            self.assertEqual(outlines(a), outlines(b), ours)

    def test_semibold_keeps_outlines_and_scales_advances(self) -> None:
        a, b = load(FONTS / "OSTSans-Semibold.ttf"), load(UPSTREAM / "selawksb.ttf")
        self.assertEqual(outlines(a), outlines(b))
        self.assertEqual(a["GPOS"], b["GPOS"])
        for ours, theirs in zip(advances(a), advances(b), strict=True):
            self.assertEqual(ours, round(theirs / 1.0165))

    def test_missing_glyph_is_a_visible_box(self) -> None:
        for ours, theirs in PAIRS.items():
            a, b = load(FONTS / ours), load(UPSTREAM / theirs)
            self.assertEqual(glyphs(b)[0], b"", f"{theirs}: Selawik's .notdef was empty")
            notdef = glyphs(a)[0]
            contours, x_min, y_min, x_max, y_max = struct.unpack(">hhhhh", notdef[:10])
            self.assertEqual(contours, 2, f"{ours}: an outer and an inner contour")
            cap = struct.unpack(">h", a["OS/2"][88:90])[0]
            self.assertEqual((y_min, y_max), (0, cap), ours)
            self.assertGreater(x_max - x_min, 600, ours)
            self.assertLessEqual(x_max, advances(a)[0], ours)
            # Inside the font's bounding box (head isn't recalculated).
            hx0, hy0, hx1, hy1 = struct.unpack(">hhhh", a["head"][36:44])
            self.assertTrue(hx0 <= x_min and hy0 <= y_min and x_max <= hx1 and y_max <= hy1, ours)

    def test_a_box_holds_all_of_its_glyph(self) -> None:
        for ours, theirs in PAIRS.items():
            a, b = load(FONTS / ours), load(UPSTREAM / theirs)
            self.assertEqual(wrong_boxes(b), {cmap(b)[c] for c in CORRECTED}, theirs)
            self.assertEqual(wrong_boxes(a), set(), ours)

    def test_a_glyph_stands_at_its_side_bearing(self) -> None:
        for ours in PAIRS:
            t = load(FONTS / ours)
            count = struct.unpack(">H", t["hhea"][34:36])[0]
            for gid, glyph in enumerate(glyphs(t)):
                if glyph:
                    at = 4 * gid + 2 if gid < count else 4 * count + 2 * (gid - count)
                    bearing = struct.unpack(">h", t["hmtx"][at : at + 2])[0]
                    # (One unit: a rounding in Selawik Semilight.)
                    self.assertAlmostEqual(bearing, box(glyph)[0], delta=1, msg=f"{ours} glyph {gid}")

    def test_names_are_ost_sans(self) -> None:
        for ours in PAIRS:
            for nid, text in names(load(FONTS / ours)):
                if nid in (0, 10, 13, 14):
                    continue
                self.assertNotIn("Selawik", text, f"{ours} name {nid}")
            family = {nid: text for nid, text in names(load(FONTS / ours))}
            self.assertTrue(family[1].startswith("OST Sans"), ours)
            self.assertTrue(family[6].startswith("OSTSans-"), ours)
            self.assertIn("Microsoft Corporation", family[0], ours)
            self.assertIn("Randy Northrup", family[0], ours)

    def test_widths_match_segoe_ui(self) -> None:
        fixture = json.loads((ROOT / "tools" / "fonts" / "testdata" / "segoe-ui-widths.json").read_text())
        strings = fixture["strings"]
        for ours, weight in (("OSTSans-Semibold.ttf", 600), ("OSTSans-Regular.ttf", 400)):
            t = load(FONTS / ours)
            adv, cm = advances(t), cmap(t)
            upem = struct.unpack(">H", t["head"][18:20])[0]
            for px in (12, 14, 16):
                segoe = fixture["widths"][f"{weight}@{px}"]
                mine = [sum(adv[min(cm.get(ord(c), 0), len(adv) - 1)] for c in s) * px / upem for s in strings]
                ratio = sum(mine) / sum(segoe)
                mean = sum(abs(x - y) for x, y in zip(mine, segoe, strict=True)) / len(segoe)
                with self.subTest(font=ours, px=px):
                    self.assertAlmostEqual(ratio, 1.0, delta=0.005, msg=f"{ours} at {px} px: ratio {ratio:.4f}")
                    self.assertLess(mean, 0.6, f"{ours} at {px} px: mean difference {mean:.2f} px")


if __name__ == "__main__":
    unittest.main()
