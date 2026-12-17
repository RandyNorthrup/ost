# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""bleed.py over synthetic windows: a chat's lines of text with a popup over them, translucent
(they show through: caught) or opaque (clear), with the popup's own text set aside.
`python3 -m unittest tools/testinfra/overlap/test_bleed.py`."""
import json
import os
import sys
import tempfile
import unittest

from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bleed  # noqa: E402

W, H = 800, 600
POPUP = {"x": 300, "y": 120, "w": 300, "h": 200}
OWN = {"x": 316, "y": 136, "w": 140, "h": 14}


def chat(bg=(255, 255, 255), ink=(36, 36, 36)):
    """A window of busy text: lines of glyph-like strokes every 24 px."""
    img = Image.new("RGB", (W, H), bg)
    d = ImageDraw.Draw(img)
    for y in range(20, H - 20, 24):
        d.text((24, y), "Message text with enough words to be busy " * 3, fill=ink)
    return img


def popup(img, alpha, bg=(255, 255, 255), ink=(36, 36, 36)):
    """The popup composited over the window at that alpha, its own line of text drawn on it."""
    over = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(over)
    x, y = POPUP["x"], POPUP["y"]
    d.rounded_rectangle((x, y, x + POPUP["w"] - 1, y + POPUP["h"] - 1), radius=8, fill=bg + (round(255 * alpha),))
    out = Image.alpha_composite(img.convert("RGBA"), over).convert("RGB")
    ImageDraw.Draw(out).text((OWN["x"], OWN["y"]), "Pin  Copy link", fill=ink)
    return out


def report(moving=False, under=None):
    if under is None:
        # (the chat's lines under the popup, as the scan lists them)
        under = [{"x": 300, "y": y, "w": 300, "h": 12} for y in range(116, 330, 24)]
    return {"name": "fixture", "window": {"w": W, "h": H}, "scroll": {"moving": moving} if moving else None,
            "surfaces": [{"kind": "popup", "a": {"type": "QQuickPopupItem", "in": "Fixture", "text": ""}, "alpha": 0.85,
                          "box": POPUP, "radius": 8, "own": [OWN], "under": under}]}


class Bleed(unittest.TestCase):
    def run_on(self, img, rep):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "w.png")
            img.save(p)
            return bleed.measure(rep, p)[0]

    def test_translucent_popup_shows_through(self):
        r = self.run_on(popup(chat(), 0.85), report())
        self.assertTrue(r["measured"])
        self.assertTrue(r["shows"], r)

    def test_faint_alpha_095_still_caught(self):
        self.assertTrue(self.run_on(popup(chat(), 0.95), report())["shows"])

    def test_opaque_popup_is_clear_with_its_own_text_set_aside(self):
        r = self.run_on(popup(chat(), 1.0), report())
        self.assertTrue(r["measured"])
        self.assertFalse(r["shows"], r)
        self.assertEqual(r["edges"], 0)

    def test_dark_and_high_contrast(self):
        for bg, ink in (((41, 41, 41), (255, 255, 255)), ((0, 0, 0), (255, 255, 0))):
            self.assertTrue(self.run_on(popup(chat(bg, ink), 0.85, bg, ink), report())["shows"])
            self.assertFalse(self.run_on(popup(chat(bg, ink), 1.0, bg, ink), report())["shows"])

    def test_own_text_not_set_aside_would_count(self):
        # (the popup's own line is what set-aside is for: without it an opaque popup isn't clear)
        rep = report(under=[{"x": 300, "y": 130, "w": 300, "h": 26}])
        rep["surfaces"][0]["own"] = []
        self.assertTrue(self.run_on(popup(chat(), 1.0), rep)["shows"])

    def test_nothing_under_is_not_measured(self):
        r = self.run_on(popup(chat(), 0.85), report(under=[]))
        self.assertFalse(r["measured"])
        self.assertFalse(r["shows"])

    def test_moving_measures_the_whole_background(self):
        # mid-flick the under boxes are a frame old: the whole background is measured
        self.assertTrue(self.run_on(popup(chat(), 0.85), report(moving=True, under=[]))["shows"])

    def test_scaled_picture(self):
        # a window grabbed at 2x device pixels: boxes are scaled
        img = popup(chat(), 0.85).resize((W * 2, H * 2))
        self.assertTrue(self.run_on(img, report())["shows"])
        self.assertFalse(self.run_on(popup(chat(), 1.0).resize((W * 2, H * 2)), report())["shows"])


class Batch(unittest.TestCase):
    def test_an_allowed_scrim_is_measured_but_never_fails(self):
        with tempfile.TemporaryDirectory() as d:
            popup(chat(), 0.85).save(os.path.join(d, "overlap-scrim-window.png"))
            rep = report()
            rep["windowAlpha"] = {"below": 0}
            rep["surfaces"][0]["allowed"] = "a modal dialog's dimming scrim"
            with open(os.path.join(d, "overlap-scrim.json"), "w") as f:
                json.dump(rep, f)
            r = bleed.measure(rep, os.path.join(d, "overlap-scrim-window.png"), True)[0]
            self.assertTrue(r["would_show"])
            self.assertFalse(r["shows"])
            self.assertEqual(bleed.main(["--all", os.path.join(d, "overlap-scrim.json")]), 0)

    def test_a_report_it_cannot_read_fails_the_batch(self):
        with tempfile.TemporaryDirectory() as d:
            popup(chat(), 1.0).save(os.path.join(d, "overlap-ok-window.png"))
            rep = report()
            rep["windowAlpha"] = {"below": 0}
            with open(os.path.join(d, "overlap-ok.json"), "w") as f:
                json.dump(rep, f)
            with open(os.path.join(d, "overlap-bad.json"), "w") as f:
                f.write("{ not json")
            ok, bad = os.path.join(d, "overlap-ok.json"), os.path.join(d, "overlap-bad.json")
            self.assertEqual(bleed.main(["--all", ok]), 0)
            self.assertEqual(bleed.main(["--all", ok, bad]), 2)


HEADER = {"x": 0, "y": 0, "w": W, "h": 60}


def header(img, last_alpha, k=1):
    """A sticky header over the window's top, opaque, its last row of device pixels drawn at
    last_alpha (the seam a fractional scale can leave), over text that scrolled under it."""
    out = img.convert("RGBA")
    h = int(HEADER["h"] * k)
    solid = Image.new("RGBA", (out.width, h - 1), (245, 245, 245, 255))
    out.alpha_composite(solid, (0, 0))
    out.alpha_composite(Image.new("RGBA", (out.width, 1), (245, 245, 245, round(255 * last_alpha))), (0, h - 1))
    ImageDraw.Draw(out).text((int(400 * k), int(20 * k)), "OST Test 3", fill=(36, 36, 36))
    return out.convert("RGB")


def header_report():
    under = [{"x": 0, "y": y, "w": W, "h": 12} for y in range(0, 60, 12)]
    return {"name": "sticky", "window": {"w": W, "h": H}, "scroll": None,
            "surfaces": [{"kind": "over-list", "a": {"type": "ChatHeader"}, "alpha": 1, "box": HEADER, "radius": 0,
                          "own": [{"x": 400, "y": 20, "w": 70, "h": 12}], "under": under}]}


class Seams(unittest.TestCase):
    def run_on(self, img, rep):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "w.png")
            img.save(p)
            return bleed.measure(rep, p)[0]

    def busy(self, k=1):
        # text scrolled under the header's foot, rows through y 60 (device)
        img = Image.new("RGB", (int(W * k), int(H * k)), (255, 255, 255))
        d = ImageDraw.Draw(img)
        for y in list(range(0, int(H * k), int(12 * k))) + [int(HEADER["h"] * k) - 6]:
            d.text((10, y), "Message text with enough words to be busy " * 4, fill=(20, 20, 20))
        return img

    def test_a_partial_alpha_last_row_is_a_seam(self):
        r = self.run_on(header(self.busy(), 0.5), header_report())
        self.assertFalse(r["shows"], r)  # (inside the inset it's opaque)
        self.assertEqual([x["edge"] for x in r["seams"]], ["bottom"], r)

    def test_an_opaque_header_has_no_seam(self):
        r = self.run_on(header(self.busy(), 1.0), header_report())
        self.assertEqual(r["seams"], [], r)
        self.assertFalse(r["shows"])

    def test_at_1_25_scale(self):
        k = 1.25
        r = self.run_on(header(self.busy(k), 0.5, k), header_report())
        self.assertEqual([x["edge"] for x in r["seams"]], ["bottom"], r)
        self.assertEqual(self.run_on(header(self.busy(k), 1.0, k), header_report())["seams"], [])


if __name__ == "__main__":
    unittest.main()
