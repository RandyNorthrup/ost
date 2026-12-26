# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""Tests for desktop/i18n/l10n.py's reading of OST's own strings."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import l10n  # noqa: E402


class RustUnescape(unittest.TestCase):
    def test_rusts_own_escapes(self):
        cases = {
            r"Couldn't rename the chat to \u{201c}%1\u{201d}": "Couldn't rename the chat to \u201c%1\u201d",
            r"caf\u{e9} \u{1F600}": "caf\u00e9 \U0001f600",
            r"a\nb\tc\r\0": "a\nb\tc\r\0",
            r"\"quoted\" and \\ and \'": "\"quoted\" and \\ and '",
            r"\x41\x7f": "A\x7f",
            # (written as is: no escape)
            "Let\u2019s try again later.": "Let\u2019s try again later.",
            "%1 of %2": "%1 of %2",
        }
        for src, want in cases.items():
            self.assertEqual(l10n.rust_unescape(src), want, src)

    def test_a_backslash_before_a_line_break_joins_the_lines(self):
        self.assertEqual(l10n.rust_unescape("one \\\n        two"), "one two")

    # The tree's own strings read without an error, \u{…} ones included
    # (failed_actions.rs's "Couldn't rename the chat to “%1”" stopped `gen`).
    def test_the_trees_strings_read(self):
        found = l10n.qml_strings()
        self.assertIn(("Couldn't rename the chat to \u201c%1\u201d", ""), found)


if __name__ == "__main__":
    unittest.main()
