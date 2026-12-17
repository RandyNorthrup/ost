# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""seethrough.py over synthetic compositor shots: OST's window over a striped desktop, opaque
(clear) and with a patch of alpha 0.5 (see-through, by its own alpha and in the monitor shot).
`python3 -m unittest tools/testinfra/overlap/test_seethrough.py`."""
import os
import sys
import tempfile
import unittest

from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import seethrough  # noqa: E402

AT = (200, 100)


def stripes():
    mon = Image.new("RGB", (1000, 700), (0, 255, 0))
    d = ImageDraw.Draw(mon)
    for i in range(-700, 1000, 16):
        d.line([(i, 0), (i + 700, 700)], fill=(255, 0, 255), width=7)
    return mon


def window():
    win = Image.new("RGBA", (400, 300), (250, 250, 250, 255))
    d = ImageDraw.Draw(win)
    for y in range(10, 300, 20):
        d.text((10, y), f"OST window text line {y}", fill=(20, 20, 20, 255))
    return win


def shots(d, state, win):
    mon = stripes()
    under = mon.crop((AT[0], AT[1], AT[0] + win.width, AT[1] + win.height)).convert("RGBA")
    mon.paste(Image.alpha_composite(under, win).convert("RGB"), AT)
    win.save(os.path.join(d, f"comp-{state}-win.png"))
    mon.save(os.path.join(d, f"comp-{state}-mon.png"))


class SeeThrough(unittest.TestCase):
    def test_opaque_window_is_clear_and_found(self):
        with tempfile.TemporaryDirectory() as d:
            shots(d, "rest", window())
            r = seethrough.check(os.path.join(d, "comp-rest-win.png"), os.path.join(d, "comp-rest-mon.png"))
            self.assertEqual((r["alphaBelow"], r["differ"], r["at"]), (0, 0, AT))
            self.assertEqual(seethrough.main([d]), 0)

    def test_a_patch_of_alpha_shows_the_stripes(self):
        with tempfile.TemporaryDirectory() as d:
            win = window()
            ImageDraw.Draw(win).rectangle((50, 50, 150, 120), fill=(250, 250, 250, 128))
            shots(d, "menu", win)
            r = seethrough.check(os.path.join(d, "comp-menu-win.png"), os.path.join(d, "comp-menu-mon.png"))
            self.assertGreater(r["alphaBelow"], 0)
            self.assertEqual(r["box"], (50, 50, 151, 121))
            self.assertEqual(seethrough.main([d]), 1)

    def test_motion_between_the_shots_is_not_see_through(self):
        # (the window shot and the monitor shot are taken apart: a menu that moved, in the
        # window's own colours, differs but shows none of the stripes)
        with tempfile.TemporaryDirectory() as d:
            win = window()
            shots(d, "moved", win)
            ImageDraw.Draw(win).rectangle((200, 150, 380, 280), fill=(255, 255, 255, 255), outline=(200, 200, 200, 255))
            win.save(os.path.join(d, "comp-moved-win.png"))
            r = seethrough.check(os.path.join(d, "comp-moved-win.png"), os.path.join(d, "comp-moved-mon.png"))
            self.assertGreater(r["differ"], 0)
            self.assertEqual(r["stripes"], 0)
            self.assertEqual(seethrough.main([d]), 0)

    def test_a_sandbox_shot_with_the_window_rectangle(self):
        # (grim's shot of a scale-2 sandbox, OST's window rectangle from sway in points)
        with tempfile.TemporaryDirectory() as d:
            mon = stripes().resize((2000, 1400))
            win = window().resize((800, 600))
            mon.paste(win.convert("RGB"), (200, 200))
            mon.save(os.path.join(d, "comp-rest-mon.png"))
            with open(os.path.join(d, "comp-rest-rect.json"), "w") as f:
                f.write('{"app_id": "io.github.RandyNorthrup.ost", "x": 100, "y": 100, "w": 400, "h": 300, "scale": 2}')
            # (the second shot, over magenta, missing: incomplete, not clear; Codex review)
            self.assertEqual(seethrough.main([d]), 2)
            mon2 = Image.new("RGB", (2000, 1400), (255, 0, 255))
            mon2.paste(win.convert("RGB"), (200, 200))
            mon2.save(os.path.join(d, "comp-rest-mon2.png"))
            self.assertEqual(seethrough.main([d]), 0)
            # a hole in it: what's behind shows in both shots, green then magenta
            ImageDraw.Draw(mon).rectangle((400, 400, 500, 450), fill=(0, 255, 0))
            mon.save(os.path.join(d, "comp-rest-mon.png"))
            ImageDraw.Draw(mon2).rectangle((400, 400, 500, 450), fill=(255, 0, 255))
            mon2.save(os.path.join(d, "comp-rest-mon2.png"))
            self.assertEqual(seethrough.main([d]), 1)

    def test_an_incomplete_pair_fails_the_check(self):
        with tempfile.TemporaryDirectory() as d:
            shots(d, "rest", window())
            window().save(os.path.join(d, "comp-menu-win.png"))  # (its monitor shot failed)
            self.assertEqual(seethrough.main([d]), 2)

    def test_a_window_it_cannot_find_in_the_monitor_shot_is_incomplete(self):
        # (Codex review: nothing compared is no evidence; a window with no detail can't be placed)
        with tempfile.TemporaryDirectory() as d:
            Image.new("RGBA", (400, 300), (250, 250, 250, 255)).save(os.path.join(d, "comp-rest-win.png"))
            stripes().save(os.path.join(d, "comp-rest-mon.png"))
            self.assertEqual(seethrough.main([d]), 2)

    def test_a_partly_see_through_patch_moves_between_two_sandbox_backgrounds(self):
        # (Codex review: 50 % white over green is (128, 255, 128), no stripe green; over a second,
        # magenta background it moves, and that's what's measured)
        with tempfile.TemporaryDirectory() as d:
            for name, bg in (("mon", (0, 255, 0)), ("mon2", (255, 0, 255))):
                mon = Image.new("RGB", (1000, 700), bg)
                win = window()
                ImageDraw.Draw(win).rectangle((50, 50, 150, 120), fill=(250, 250, 250, 128))
                under = mon.crop((100, 100, 500, 400)).convert("RGBA")
                mon.paste(Image.alpha_composite(under, win).convert("RGB"), (100, 100))
                mon.save(os.path.join(d, f"comp-menu-{name}.png"))
            with open(os.path.join(d, "comp-menu-rect.json"), "w") as f:
                f.write('{"x": 100, "y": 100, "w": 400, "h": 300, "scale": 1}')
            self.assertEqual(seethrough.main([d]), 1)
            # opaque: nothing moves
            for name, bg in (("mon", (0, 255, 0)), ("mon2", (255, 0, 255))):
                mon = Image.new("RGB", (1000, 700), bg)
                mon.paste(window().convert("RGB"), (100, 100))
                mon.save(os.path.join(d, f"comp-menu-{name}.png"))
            self.assertEqual(seethrough.main([d]), 0)

    def test_a_window_on_an_output_left_of_the_first_is_found_at_its_place_in_that_output(self):
        # (Codex review: the sandbox's second output starts at x -1920; the shots are of the
        # window's own output, so its rectangle is moved to that output's origin)
        with tempfile.TemporaryDirectory() as d:
            for name, bg in (("mon", (0, 255, 0)), ("mon2", (255, 0, 255))):
                mon = Image.new("RGB", (1000, 700), bg)
                mon.paste(window().convert("RGB"), (100, 100))
                mon.save(os.path.join(d, f"comp-left-{name}.png"))
            with open(os.path.join(d, "comp-left-rect.json"), "w") as f:
                f.write('{"x": -1820, "y": 100, "w": 400, "h": 300, "origin": [-1920, 0], "scale": 1}')
            self.assertEqual(seethrough.main([d]), 0)


if __name__ == "__main__":
    unittest.main()
