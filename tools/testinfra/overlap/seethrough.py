#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""seethrough.py: does the desktop show through OST's window? The compositor's half of the window
alpha check (translucency-sweep.sh --compositor), over its pairs of KDE spectacle shots:

    seethrough.py <dir>        # comp-<state>-win.png (OST's active window, no decoration or
                               # shadow) and comp-<state>-mon.png (the whole monitor, a striped
                               # window kept behind OST)

For each state: (1) the window shot's own alpha (KWin keeps an ARGB surface's alpha: any pixel
below 255 is see-through); (2) the window shot found in the monitor shot (a row of it matched
byte for byte) and the two compared: inside OST's window, pixels that differ are where what's
behind OST shows through: those coloured like the stripes (green #00ff00, magenta #ff00ff) in the
monitor shot and not in the window shot (the shots are ~0.5 s apart, so motion alone differs too).
A sandbox's shots (comp-<state>-mon.png over a green background, -mon2.png over magenta, and
-rect.json, OST's window): pixels in the window that moved toward magenta, even partly, show
what's behind OST; a state missing either shot or its rectangle is incomplete.
One line per state,
SEE-THROUGH or clear; exits 1 when any state is see-through, 0 when none, 2 when a state's shots
are incomplete or nothing could be checked. Needs only Pillow.
"""
import glob
import json
import os
import sys

from PIL import Image, ImageChops


def locate(win, mon):
    """(x, y) of the window shot inside the monitor shot, or None: stretches of its rows with
    detail in them (text, not a plain fill) found byte for byte give the places it may be; the one
    where the whole window differs least wins."""
    w, h = win.size
    wb, mb = win.tobytes(), mon.tobytes()
    stride, mstride, seg_w = w * 3, mon.width * 3, 48
    places = set()
    for ry in range(h // 10, h - h // 10, max(1, h // 12)):
        for sx in range(0, w - seg_w, max(1, w // 8)):
            seg = wb[ry * stride + sx * 3: ry * stride + (sx + seg_w) * 3]
            if len(set(seg[i:i + 3] for i in range(0, len(seg), 3))) < 6:
                continue
            for y in range(mon.height):
                start = y * mstride
                x = mb.find(seg, start, start + mstride)
                while x >= 0 and len(places) < 64:
                    if (x - start) % 3 == 0:
                        ox, oy = (x - start) // 3 - sx, y - ry
                        if 0 <= ox and 0 <= oy and ox + w <= mon.width and oy + h <= mon.height:
                            places.add((ox, oy))
                    x = mb.find(seg, x + 1, start + mstride)
            break

    def differ(p):
        d = ImageChops.difference(mon.crop((p[0], p[1], p[0] + w, p[1] + h)), win).convert("L")
        return d.point(lambda v: 255 if v > 24 else 0).histogram()[255]

    return min(places, key=differ) if places else None


def check(win_path, mon_path):
    win_rgba = Image.open(win_path).convert("RGBA")
    low = sum(win_rgba.getchannel("A").histogram()[:255])
    win = win_rgba.convert("RGB")
    mon = Image.open(mon_path).convert("RGB")
    at = locate(win, mon)
    out = {"alphaBelow": low, "found": at is not None, "stripes": 0}
    if at:
        crop = mon.crop((at[0], at[1], at[0] + win.width, at[1] + win.height))
        diff = ImageChops.difference(crop, win).convert("L").point(lambda v: 255 if v > 24 else 0)
        out["differ"] = diff.histogram()[255]
        out["box"] = diff.getbbox()
        out["at"] = at
        # The stripes' own colours (green #00ff00, magenta #ff00ff) where the window has none:
        # what's behind showing through. (The two shots are ~0.5 s apart, so while something moves
        # they differ anyway; only the stripes' colours tell see-through from motion.)
        out["stripes"] = stripy(crop, diff) - stripy(win, diff)
    return out


def moved(over_green, over_magenta):
    """Pixels that moved from one background to the other: red and blue up and green down by more
    than 20 each (an alpha of 0.92 over them moves each by ~20; motion between the two shots
    rarely moves all three that way)."""
    r1, g1, b1 = over_green.split()
    r2, g2, b2 = over_magenta.split()
    up_r = ImageChops.subtract(r2, r1).point(lambda v: 255 if v > 20 else 0)
    up_b = ImageChops.subtract(b2, b1).point(lambda v: 255 if v > 20 else 0)
    down_g = ImageChops.subtract(g1, g2).point(lambda v: 255 if v > 20 else 0)
    return ImageChops.multiply(ImageChops.multiply(up_r, up_b), down_g).histogram()[255]


def stripy(img, mask):
    """Pixels under `mask` of the stripes' own green (G > 230, R and B < 60: no UI colour, not even
    a presence dot, is that green). Only the green: the overlap scan outlines its findings in
    magenta while it saves its marked picture, and those outlines show on screen for a frame. A
    window that's only partly see-through shows in the window shot's own alpha instead."""
    r, g, b = img.split()
    low_r, low_b = r.point(lambda v: 255 if v < 60 else 0), b.point(lambda v: 255 if v < 60 else 0)
    pure = ImageChops.multiply(g.point(lambda v: 255 if v > 230 else 0), ImageChops.multiply(low_r, low_b))
    return ImageChops.multiply(pure, mask).histogram()[255]


def main(argv):
    if not argv:
        print(__doc__.strip().split("\n\n")[1], file=sys.stderr)
        return 2
    d = argv[0]
    wins = sorted(glob.glob(os.path.join(d, "comp-*-win.png")))
    rects = sorted(glob.glob(os.path.join(d, "comp-*-rect.json")))
    if not wins and not rects:
        print(f"seethrough: no comp-*-win.png or comp-*-rect.json in {d}", file=sys.stderr)
        return 2
    bad = incomplete = checked = 0
    # (a sandbox's shots: the whole layout and OST's window rectangle in it; the stripes' own green
    # inside that rectangle is the desktop behind OST showing through)
    for rp in rects:
        mp = rp[:-10] + "-mon.png"
        state = os.path.basename(rp)[5:-10]
        try:
            with open(rp) as f:
                r = json.loads(f.read() or "null")
            mon = Image.open(mp).convert("RGB")
        except (OSError, ValueError):
            r = None
        if not r:
            incomplete += 1
            print(f"incomplete {state} (no window rectangle or no shot)")
            continue
        checked += 1
        # (the window's rectangle is in the layout's points; the shots are of the output it's on,
        # whose origin is `origin` and scale `scale`)
        k = float(r.get("scale") or 1)
        ox, oy = (r.get("origin") or [0, 0])[:2]
        x0, y0 = r["x"] - ox, r["y"] - oy
        box = (int(x0 * k), int(y0 * k), int((x0 + r["w"]) * k), int((y0 + r["h"]) * k))
        crop = mon.crop(box)
        m2 = rp[:-10] + "-mon2.png"
        try:
            over_magenta = Image.open(m2).convert("RGB").crop(box)
        except OSError:
            # (the green shot alone can't show a partly see-through window: incomplete)
            incomplete += 1
            checked -= 1
            print(f"incomplete {state} (no second shot over magenta)")
            continue
        # the same window over green, then over magenta: a pixel that moved toward magenta (red
        # and blue up, green down, together) lets what's behind it through, even partly
        n = moved(crop, over_magenta)
        bad += n > 20
        print(f"{'SEE-THROUGH' if n > 20 else 'clear'} {state} moved={n} window={box}")
    for wp in wins:
        mp = wp[:-8] + "-mon.png"
        state = os.path.basename(wp)[5:-8]
        if not os.path.exists(mp):
            incomplete += 1
            print(f"incomplete {state} (no monitor shot)")
            continue
        r = check(wp, mp)
        if not r["found"]:
            # (nothing was compared: not evidence that the desktop doesn't show through)
            incomplete += 1
            print(f"incomplete {state} alpha<255={r['alphaBelow']} (the window wasn't found in the monitor shot)")
            bad += r["alphaBelow"] > 0
            continue
        checked += 1
        see = r["alphaBelow"] > 0 or r.get("stripes", 0) > 20
        bad += see
        where = " (not found in the monitor shot)"
        if r["found"]:
            where = f" stripes={r['stripes']} differ={r['differ']} box={r['box']} at={r['at']}"
        print(f"{'SEE-THROUGH' if see else 'clear'} {state} alpha<255={r['alphaBelow']}{where}")
    # (a state that couldn't be checked isn't a clear one)
    if incomplete or not checked:
        return 2
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
