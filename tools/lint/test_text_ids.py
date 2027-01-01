# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""tools/lint/text_ids.py: a text in neither language list fails, the known
ones are named, and their list only shrinks (TASK-1346)."""

import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import text_ids as t  # noqa: E402


class Tree(unittest.TestCase):
    """A small tree: one QML file, one Rust file, the two lists and a baseline."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = tmp.name
        for d in ("qml", "src", "i18n"):
            os.mkdir(os.path.join(self.dir, d))
        self.baseline = os.path.join(self.dir, "baseline.txt")
        self.put("i18n/ids.json", json.dumps([["Join", "", "calling:k1", []], ["Open", "files:k2", "files:k2", []]]))
        self.put("i18n/untranslated.txt", '# head\n"About OST"\t\tA.qml:1\t\n')
        self.put("baseline.txt", t.HEADER)
        self.put("src/a.rs", "")
        for target, name, value in (
            (t.l10n, "QML", os.path.join(self.dir, "qml")),
            (t.l10n, "RUST", [os.path.join(self.dir, "src")]),
            (t, "I18N", os.path.join(self.dir, "i18n")),
            (t, "BASELINE", self.baseline),
        ):
            p = mock.patch.object(target, name, value)
            p.start()
            self.addCleanup(p.stop)

    def put(self, name, text):
        with open(os.path.join(self.dir, name), "w", encoding="utf-8") as f:
            f.write(text)

    def known(self, *keys):
        self.put("baseline.txt", t.HEADER + "".join(t.line_of(k) + "\n" for k in keys))

    def run_it(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = t.main(list(args))
        return code, out.getvalue()

    def test_texts_in_a_list_pass(self):
        self.put("qml/A.qml", 'Text { text: qsTr("Join") + qsTr("About OST") + qsTr("Open", "files:k2") }')
        code, out = self.run_it()
        self.assertEqual(code, 0, out)
        self.assertIn("3 texts", out)

    def test_a_text_in_neither_list_fails_with_its_place(self):
        self.put("qml/A.qml", 'Item {}\nText { text: qsTr("Leave") }')
        self.put("src/a.rs", 'fn a() { tr("Say \\u{201c}hi\\u{201d}"); }')
        code, out = self.run_it()
        self.assertEqual(code, 1)
        self.assertIn('A.qml:2: "Leave"\t', out)
        self.assertIn('a.rs:1: "Say \u201chi\u201d"\t', out)
        self.assertIn("2 text(s) in neither", out)

    def test_the_second_argument_makes_another_text(self):
        self.put("qml/A.qml", 'Text { text: qsTr("Open") + qsTr("Join", "calendar:k9") }')
        code, out = self.run_it()
        self.assertEqual(code, 1)
        self.assertIn('"Open"\t\n', out)
        self.assertIn('"Join"\tcalendar:k9\n', out)

    def test_a_text_from_teams_answer_needs_no_list(self):
        self.put("qml/A.qml", 'Text { text: qsTr("Who can bypass the lobby?", "reply:lobby") }')
        self.assertEqual(self.run_it()[0], 0)

    def test_a_text_only_a_rust_test_holds_needs_no_list(self):
        self.put("qml/A.qml", 'Text { text: qsTr("Join") }')
        self.put("src/a_tests.rs", 'fn t() { tr("%n pears"); tr("Leave"); }')
        self.assertEqual(self.run_it()[0], 0)
        # (The app has it too: it's asked for.)
        self.put("src/a.rs", 'fn a() { tr("Leave"); }')
        code, out = self.run_it()
        self.assertEqual(code, 1)
        self.assertIn('"Leave"', out)
        self.assertNotIn("pears", out)

    def test_a_rust_text_behind_a_variable_is_read_where_its_written(self):
        self.put("qml/A.qml", 'Text { text: qsTr("Join") }')
        cases = {
            # (file, source): the texts it must name
            "failed_actions.rs": (
                '/// ("Couldn\'t …")\nfn action() { match x { A => "Couldn\'t add it",'
                ' B => {\n "Couldn\'t drop it" } } }\n'
                "fn told(action: &str) { tr(action) }",
                ["Couldn't add it", "Couldn't drop it"],
            ),
            "settings_search.rs": (
                'e(T("One"), F("Two %1", P1), P("Three", "Four"), I("Five", "calling:k5"));\nfn text() { tr(s) }',
                ["Five", "Four", "One", "Three", "Two %1"],
            ),
            "autosuggest.rs": ('d(("Six", "autosuggest:k6"),);\ntr_id(d.heading.0, d.heading.1)', ["Six"]),
            "b.rs": (
                'tr(match (a, b) { (true, "x") => { "Seven" } _ => "Eight (8)" }); tr(if a { "Nine" } else { "Ten" });'
                ' failed_actions::told(\n "Eleven", e)',
                ["Eight (8)", "Eleven", "Nine", "Seven", "Ten"],
            ),
        }
        for name, (src, texts) in cases.items():
            self.put(f"src/{name}", src)
            code, out = self.run_it()
            self.assertEqual(code, 1, name)
            named = [x.split(": ", 1)[1].split("\t")[0] for x in out.splitlines() if "\t" in x]
            self.assertEqual(sorted(map(json.loads, named)), texts, name)
            self.assertNotIn("variable", out, name)
            self.put(f"src/{name}", "")

    def test_a_variable_nobody_can_follow_fails_with_its_place(self):
        self.put("qml/A.qml", 'Text { text: qsTr("Join") }')
        self.put("src/a.rs", "fn tr(s: &str) {}\n// tr(comment)\nfn a(line: &str) { tr(line) }\n")
        code, out = self.run_it()
        self.assertEqual(code, 1)
        self.assertIn("a.rs:3: tr() gets a variable", out)
        self.assertEqual(out.count("gets a variable"), 1)
        # (In a test file it shows nothing to anybody.)
        self.put("src/a.rs", "")
        self.put("src/a_tests.rs", "fn a(line: &str) { tr(line) }")
        self.assertEqual(self.run_it()[0], 0)

    def test_quotes_and_brackets_that_are_no_texts_dont_mislead(self):
        self.put("qml/A.qml", 'Text { text: qsTr("Join") }')
        self.put(
            "src/a.rs",
            "fn a() { tr(match c { '\"' => \"One\", // it's a \"quote\n"
            " ')' | '\\'' | '\\\\' => \"Two )\", /* ( \" */ _ => \"Three\" }); tr(x) }",
        )
        code, out = self.run_it()
        self.assertEqual(code, 1)
        for text in ('"One"', '"Two )"', '"Three"', "a.rs:2: tr() gets a variable"):
            self.assertIn(text, out)
        self.assertEqual(out.count("gets a variable"), 1)
        # What can't be read is named with its place, not a crash.
        for bad in ('tr(r"One")', 'tr(if a { r#"a "b" c"# } else { "Two" })', 'tr(if a { "Two" '):
            self.put("src/a.rs", f"\nfn a() {{ {bad} }}")
            code, out = self.run_it()
            self.assertEqual(code, 1, bad)
            self.assertIn("a.rs:2: tr() gets a variable (or a raw string)", out, bad)

    def test_a_new_text_cant_take_a_known_ones_place(self):
        self.known(("Leave", ""))
        self.put("qml/A.qml", 'Text { text: qsTr("Leave") }')
        self.assertEqual(self.run_it()[0], 0)
        # (As many missing as before, but not the same one.)
        self.put("qml/A.qml", 'Text { text: qsTr("Hang up") }')
        code, out = self.run_it()
        self.assertEqual(code, 1)
        self.assertIn('"Hang up"', out)

    def test_update_only_takes_out(self):
        self.known(("Join", ""), ("Leave", ""), ("Old", ""))
        self.put("qml/A.qml", 'Text { text: qsTr("Leave") + qsTr("Join") + qsTr("Hang up") }')
        code, out = self.run_it()
        self.assertEqual(code, 1)
        self.assertIn("note: 2 of the baseline's texts", out)
        code, out = self.run_it("--update")
        self.assertEqual(code, 1, "the new text still fails")
        self.assertEqual(t.read_lines(self.baseline), [("Leave", "")])

    def test_a_note_alone_doesnt_fail(self):
        self.known(("Join", ""))
        self.put("qml/A.qml", 'Text { text: qsTr("Join") }')
        code, out = self.run_it()
        self.assertEqual(code, 0)
        self.assertIn("1 of the baseline's texts", out)

    def test_nothing_read_isnt_a_pass(self):
        code, out = self.run_it()
        self.assertEqual(code, 1)
        self.assertIn("no text read", out)

    def test_a_line_that_names_no_text_fails(self):
        self.put("qml/A.qml", 'Text { text: qsTr("Join") }')
        for bad in ("Leave\t\n", '"Leave"\n', "3\t\n"):
            self.put("baseline.txt", t.HEADER + bad)
            code, out = self.run_it()
            self.assertEqual(code, 1, bad)
            self.assertIn("baseline.txt:3", out)

    def test_a_text_with_line_ends_keeps_its_line(self):
        keys = [("a\nb\r\n", ""), ("c\u2028d", "x:k1"), ('say "hi"\t', "")]
        self.known(*keys)
        self.assertEqual(t.read_lines(self.baseline), keys)


class Baseline(unittest.TestCase):
    def test_the_trees_own_is_sorted_and_names_each_once(self):
        lines = t.read_lines(t.BASELINE)
        self.assertEqual(lines, sorted(set(lines)))


if __name__ == "__main__":
    unittest.main()
