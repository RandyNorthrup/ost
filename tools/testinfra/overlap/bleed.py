#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""bleed.py: does what's under a surface show through it? The pixel half of the overlap scan's
opacity rules (desktop/qml/overlap_check.mjs, opts.opacity; Randy 2026-12-16: translucent menus,
hover bars and sticky bars over a chat read as overlaps).

    bleed.py <overlap-<name>.json> [<picture>] [--json] [--clear]
    bleed.py --all <overlap-*.json>... [--json] [--clear]

The scan's report lists each surface (a popup, a bar laid over a list, a sticky header, a
translucent fill) with its box, its background's alpha, its own content (`own`) and the text and
pictures under it (`under`), in window pixels. For each, over the saved window picture, this
measures the edges in the surface's background where content sits under it: its box, inset from
its edges and rounded corners, kept to the `under` boxes, with its own content and the edges of
its smaller fills set aside. A solid fill there has none (a gradient's steps are far below the
threshold), so edges there are what's under showing through. With the list moving (a scan mid
flick, `scroll.moving`), what's under has moved by a frame or two before the picture is taken, so
the whole background (less its own content) is measured instead.

A surface "shows through" when at least 1% of the measured pixels, and at least 12, step by more
than 6 grey levels from a neighbour (an alpha of 0.95 over black text on white steps by ~13; 0.98
isn't caught). Its seams are checked too: the two rows (and columns) of device pixels just inside
each edge, which that inset leaves out. At a fractional scale (QT_SCALE_FACTOR=1.25, 1.5) a sticky
bar's last row can be drawn at partial alpha; a line that steps along itself in 6 pixels or more,
2% of it, is a seam where what's under shows through.
The picture is the window's own frame (overlap-<name>-window.png, grabbed with the walk, alpha
kept) when the scan saved one, else the item tree's grab (overlap-<name>.png). The report's
`windowAlpha` says where that frame's alpha is below 255: a compositor that blends the window
over what's behind it (Randy's does) shows the desktop through each such pixel (an ALPHA line).
Prints a line per surface that shows through or has a seam (--clear: every surface measured), and
the ALPHA line; a surface the scan's allowances cover (`allowed`: a scrim or fade as Teams draws
it) is measured but never fails. Exits 1 when there is any, 0 when none, 2 when a report or its
picture couldn't be read (with --all, after checking the rest). --json prints the
results as JSON instead. Needs only Pillow.
"""
import json
import math
import os
import sys

from PIL import Image, ImageChops, ImageDraw

STEP = 6          # grey levels between neighbours that count as an edge
MIN_FRAC = 0.01   # share of the measured pixels that must be edges
MIN_EDGES = 12    # and at least this many
MIN_PIXELS = 40   # fewer measured pixels than this: not measured
INSET = 3         # px kept off a surface's edge (its border, anti-aliasing)
OWN_PAD = 3       # px around its own content set aside


def edge_map(grey):
    """Edge maps (255 where a pixel steps by more than STEP, else 0): (along rows: from its right
    neighbour; along columns: from the one under it; either)."""
    w, h = grey.size

    def step(dx, dy):
        e = ImageChops.difference(grey, ImageChops.offset(grey, dx, dy)).point(lambda v: 255 if v > STEP else 0)
        # (offset wraps around: the last column or row compares with the first)
        d = ImageDraw.Draw(e)
        if dx:
            d.line([(w - 1, 0), (w - 1, h - 1)], fill=0)
        else:
            d.line([(0, h - 1), (w - 1, h - 1)], fill=0)
        return e

    along_rows, along_cols = step(-1, 0), step(0, -1)
    return along_rows, along_cols, ImageChops.lighter(along_rows, along_cols)


def scaled(r, k):
    return (r["x"] * k, r["y"] * k, (r["x"] + r["w"]) * k, (r["y"] + r["h"]) * k)


def region(surface, size, k, moving):
    """The mask (mode L, 255 measured) of a surface's background to measure."""
    m = Image.new("L", size, 0)
    d = ImageDraw.Draw(m)
    x0, y0, x1, y1 = scaled(surface["box"], k)
    ins = INSET * k
    box = (x0 + ins, y0 + ins, x1 - ins - 1, y1 - ins - 1)
    if box[2] <= box[0] or box[3] <= box[1]:
        return m
    d.rectangle(box, fill=255)
    # (rounded corners: what's outside the curve is under it, not it)
    rad = (surface.get("radius") or 0) * k
    if rad > ins:
        c = rad - ins
        for cx, cy in ((box[0], box[1]), (box[2] - c, box[1]), (box[0], box[3] - c), (box[2] - c, box[3] - c)):
            d.rectangle((cx, cy, cx + c, cy + c), fill=0)
    if not moving:
        keep = Image.new("L", size, 0)
        dk = ImageDraw.Draw(keep)
        for u in surface.get("under") or []:
            dk.rectangle(scaled(u, k), fill=255)
        m = ImageChops.multiply(m, keep)
        d = ImageDraw.Draw(m)
    pad = OWN_PAD * k
    for o in surface.get("own") or []:
        ox0, oy0, ox1, oy1 = scaled(o, k)
        if o.get("edge"):
            # a smaller fill inside it (a row's hover tint): only its edges are its own
            d.rectangle((ox0 - pad, oy0 - pad, ox1 + pad, oy1 + pad), outline=0, width=int(2 * pad) + 1)
        else:
            d.rectangle((ox0 - pad, oy0 - pad, ox1 + pad, oy1 + pad), fill=0)
    return m


def count(mask):
    return mask.histogram()[255]


def seams(surface, size, k, moving, along_rows, along_cols):
    """The rows (and columns) of device pixels just inside each edge of a surface: at a fractional
    scale its last row can be drawn at partial alpha, a 1-px seam where what scrolls under shows
    through. Each such line, its corners, own content and (when still) all but where content sits
    under it set aside, steps along itself (a row from pixel to pixel) wherever something under
    shows. Returns the lines that do: [{ edge, at, edges, pixels }]."""
    x0, y0, x1, y1 = scaled(surface["box"], k)
    rad = max((surface.get("radius") or 0) * k, 2 * k)
    keep = None
    if not moving:
        keep = Image.new("L", size, 0)
        dk = ImageDraw.Draw(keep)
        for u in surface.get("under") or []:
            ux0, uy0, ux1, uy1 = scaled(u, k)
            dk.rectangle((ux0 - 2, uy0 - 2, ux1 + 2, uy1 + 2), fill=255)
    own = Image.new("L", size, 255)
    do = ImageDraw.Draw(own)
    pad = OWN_PAD * k
    for o in surface.get("own") or []:
        ox0, oy0, ox1, oy1 = scaled(o, k)
        do.rectangle((ox0 - pad, oy0 - pad, ox1 + pad, oy1 + pad), fill=0)
    out = []
    lines = []
    for i in (0, 1):
        lines.append(("top", int(math.ceil(y0)) + i, True))
        lines.append(("bottom", int(math.floor(y1)) - 1 - i, True))
        lines.append(("left", int(math.ceil(x0)) + i, False))
        lines.append(("right", int(math.floor(x1)) - 1 - i, False))
    for edge, at, row in lines:
        m = Image.new("L", size, 0)
        dm = ImageDraw.Draw(m)
        if row:
            if not (y0 <= at < y1):
                continue
            dm.line([(x0 + rad, at), (x1 - rad - 2, at)], fill=255)
        else:
            if not (x0 <= at < x1):
                continue
            dm.line([(at, y0 + rad), (at, y1 - rad - 2)], fill=255)
        m = ImageChops.multiply(m, own)
        if keep is not None:
            m = ImageChops.multiply(m, keep)
        px = count(m)
        if px < 8:
            continue
        e = count(ImageChops.multiply(m, along_rows if row else along_cols))
        if e >= 6 and e >= 0.02 * px:
            out.append({"edge": edge, "at": at, "edges": e, "pixels": px})
    return out


def measure(report, picture, still=False):
    """One result per listed surface: { kind, a, alpha, pixels, edges, frac, shows, seams }. `still`:
    the picture was taken with the walk (the window's own frame), so nothing moved between."""
    img = Image.open(picture).convert("L")
    win = report.get("window") or {}
    k = img.width / win["w"] if win.get("w") else 1.0
    along_rows, along_cols, edges = edge_map(img)
    moving = not still and bool((report.get("scroll") or {}).get("moving"))
    out = []
    for s in report.get("surfaces") or []:
        m = region(s, img.size, k, moving)
        px = count(m)
        e = count(ImageChops.multiply(m, edges)) if px else 0
        frac = e / px if px else 0.0
        sm = seams(s, img.size, k, moving, along_rows, along_cols)
        # (a scrim or fade an allowance covers, as Teams draws them: measured, never a failure)
        allowed = s.get("allowed") or ""
        shows = px >= MIN_PIXELS and e >= MIN_EDGES and frac >= MIN_FRAC
        out.append({
            "kind": s.get("kind"), "a": s.get("a"), "alpha": s.get("alpha"), "box": s.get("box"),
            "pixels": px, "edges": e, "frac": round(frac, 4), "measured": px >= MIN_PIXELS or bool(sm),
            "shows": shows and not allowed, "seams": [] if allowed else sm, "moving": moving,
            "allowed": allowed, "would_show": shows,
        })
    return out


def say(a):
    a = a or {}
    return f"{a.get('type', '?')} in {a.get('in', '')} {(a.get('text') or '')[:40]}"


def picture_of(rep, report):
    """The picture to measure: the window's own frame (overlap-<name>-window.png, grabbed with the
    walk) when the scan saved one, else the item tree's grab (overlap-<name>.png)."""
    base = rep[:-5] if rep.endswith(".json") else rep
    if report.get("windowAlpha") and os.path.exists(base + "-window.png"):
        return base + "-window.png", True
    return base + ".png", False


def alpha_line(report):
    """Where the window's frame has alpha below 255 (a compositor that blends the window shows
    what's behind it there), or None."""
    a = report.get("windowAlpha") or {}
    if not a.get("below"):
        return None
    fmt = a.get("format") or {}
    return (f"ALPHA {report.get('name')} below={a['below']} minAlpha={a.get('minAlpha')} box={a.get('box')}"
            f" format.alpha={fmt.get('alphaBufferSize')} color={fmt.get('color')}")


def main(argv):
    args = [a for a in argv if not a.startswith("--")]
    if not args:
        print(__doc__.strip().split("\n\n")[1], file=sys.stderr)
        return 2
    reps = args if "--all" in argv else args[:1]
    bad = unreadable = 0
    for rep in reps:
        try:
            with open(rep) as f:
                report = json.load(f)
            if not isinstance(report, dict):
                raise ValueError("not a scan report")
            pic, still = (args[1], False) if len(args) > 1 and "--all" not in argv else picture_of(rep, report)
            # (nothing listed: no picture to open)
            results = measure(report, pic, still) if report.get("surfaces") else []
        except (OSError, ValueError, KeyError) as e:
            print(f"bleed: {rep}: {e}", file=sys.stderr)
            # (the rest are still checked; the batch fails all the same: a report it couldn't
            # check isn't a clear one)
            unreadable += 1
            if "--all" in argv:
                continue
            return 2
        if "--json" in argv:
            print(json.dumps({"name": report.get("name"), "theme": report.get("theme"), "picture": pic,
                              "windowAlpha": report.get("windowAlpha"), "results": results}))
        else:
            for r in results:
                if not r["measured"] or (not r["shows"] and not r["seams"] and "--clear" not in argv):
                    continue
                verdict = "SHOWS-THROUGH" if r["shows"] else "SEAM" if r["seams"] else "clear"
                verdict = "allowed" if r["allowed"] and verdict == "clear" else verdict
                moving = " moving" if r["moving"] else ""
                seam = "".join(f" seam={x['edge']}@{x['at']}:{x['edges']}/{x['pixels']}" for x in r["seams"])
                print(f"{verdict} {report.get('name')} {r['kind']} alpha={r['alpha']} edges={r['edges']}/{r['pixels']}"
                      f" ({100 * r['frac']:.1f}%){seam}{moving} {say(r['a'])}")
            line = alpha_line(report)
            if line:
                print(line)
        bad += any(r["shows"] or r["seams"] for r in results) or bool(alpha_line(report))
    if unreadable:
        print(f"bleed: {unreadable} of {len(reps)} reports could not be checked", file=sys.stderr)
        return 2
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
