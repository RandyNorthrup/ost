# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""third_party_notices.py's icon modes (--check-icons, --write-icons): the
desktop notices' list of each Fluent icon's source, checked and rewritten
with no cargo-about, so an icon added without its line fails in
`tools/lint/lint.sh py` instead of CI's Dependency audit (#922)."""
import contextlib
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import fluent_icons  # noqa: E402
import third_party_notices as notices  # noqa: E402


@contextlib.contextmanager
def with_an_extra_icon():
    """fluent_icons.manifest() with one more row, as adding an icon (its file and its
    fluent-sources.tsv row) does; fluent_icons.check() passes, as it would then."""
    commits, rows = fluent_icons.manifest()
    extra = ("zz-test-16.svg", "1.1.347", "assets/ZZ Test/SVG/ic_fluent_zz_test_16_regular.svg", "-")
    with mock.patch.object(fluent_icons, "manifest", return_value=(commits, rows + [extra])), \
            mock.patch.object(fluent_icons, "check", return_value=[]):
        yield


class IconList(unittest.TestCase):
    def setUp(self):
        self.current = notices.DESKTOP_OUT.read_bytes().decode()

    def test_the_notices_hold_the_list_as_written(self):
        self.assertEqual(notices.with_icons(self.current), self.current)
        notices.icons_only(write=False)

    def test_an_icon_without_its_line_fails_the_check(self):
        with with_an_extra_icon(), self.assertRaises(SystemExit) as e:
            notices.icons_only(write=False)
        self.assertIn("--write-icons", str(e.exception.code))

    def test_write_icons_changes_only_the_list(self):
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d) / "THIRD-PARTY-NOTICES.md"
            out.write_text(self.current)
            with with_an_extra_icon(), mock.patch.object(notices, "DESKTOP_OUT", out), \
                    mock.patch.object(notices, "ROOT", pathlib.Path(d)):
                notices.icons_only(write=True)
                notices.icons_only(write=False)
            written = out.read_text()
        line = "icons/zz-test-16.svg: 1.1.347 assets/ZZ Test/SVG/ic_fluent_zz_test_16_regular.svg"
        self.assertEqual(written.replace(line + "\n", "", 1), self.current)
        before, after = written.split(line)
        self.assertIn(notices.ICONS_FROM, before)
        self.assertIn(notices.ICONS_TO, after)

    def test_notices_without_the_list_say_so(self):
        with self.assertRaises(SystemExit):
            notices.with_icons("# Third-party notices: OST desktop\n")


if __name__ == "__main__":
    unittest.main()
