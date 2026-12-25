# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""Tests for tools/lint/qml_format_date.py (TASK-1160)."""
import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

sys.path.insert(0, os.path.dirname(__file__))
import qml_format_date  # noqa: E402

# ChannelMeetingsPane.qml as main had it: the weekday of a meeting at
# 4:00 PM Pacific in winter (00:00:00 UTC) was the next day's.
PANE_BEFORE = """    function timeText(m) {
        const s = new Date(m.start), e = new Date(m.end)
        if (isNaN(s) || isNaN(e)) return ""
        return qsTr("%1 %2 - %3").arg(Qt.formatDate(s, "dddd")).arg(pane.th.time(s)).arg(pane.th.time(e))
    }
"""

PANE_AFTER = PANE_BEFORE.replace("Qt.formatDate(s,", "pane.th.fmtDate(s,")


class QmlFormatDate(unittest.TestCase):
    def test_the_panes_call_is_found(self):
        self.assertEqual([n for n, _, _ in qml_format_date.uses(PANE_BEFORE)], [4])

    def test_the_fix_is_clean(self):
        self.assertEqual(qml_format_date.uses(PANE_AFTER), [])

    def test_every_spelling_of_the_call(self):
        for src in ('text: Qt.formatDate(d, "MMM")', "x = Qt.formatDate(d)", "Qt . formatDate (d)",
                    'a + Qt.formatDate(new Date(t), "M/d") // the month'):
            self.assertEqual(len(qml_format_date.uses(src)), 1, src)

    def test_from_locale_date_string_too(self):
        # Its QDate comes back as the day's UTC midnight: Sat Jan 2 16:00
        # in Pacific time for "2027-01-03" (Qt 6.11.2).
        found = qml_format_date.uses('const d = Date.fromLocaleDateString(Qt.locale(), s, "yyyy-MM-dd")')
        self.assertEqual(len(found), 1)
        self.assertIn("LocalDate.parse", found[0][2])

    def test_comments_strings_and_other_names_are_not_calls(self):
        for src in ("// Qt.formatDate( gives the UTC day", "/* Qt.formatDate(d) */ x = 1",
                    "/* one\n   Qt.formatDate(d)\n*/", 'log("Qt.formatDate(d)")',
                    "Qt.formatDateTime(d, f)", "Qt.formatTime(d, f)", "theme.fmtDate(d, f)",
                    "myQt.formatDate(d)", "Qt.formatDates"):
            self.assertEqual(qml_format_date.uses(src), [], src)

    def test_main_names_the_file_line_and_the_replacement(self):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "Pane.qml"), "w", encoding="utf-8") as f:
                f.write(PANE_BEFORE)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(qml_format_date.main([d]), 1)
            self.assertIn(os.path.join(d, "Pane.qml") + ":4:", out.getvalue())
            self.assertIn("00:00:00 UTC", out.getvalue())
            self.assertIn("theme.fmtDate", out.getvalue())
            with open(os.path.join(d, "Pane.qml"), "w", encoding="utf-8") as f:
                f.write(PANE_AFTER)
            with redirect_stdout(io.StringIO()):
                self.assertEqual(qml_format_date.main([d]), 0)


if __name__ == "__main__":
    unittest.main()
