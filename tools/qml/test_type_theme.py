# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Tests for tools/qml/type_theme.py (TASK-0666)."""

import contextlib
import io
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import type_theme as T  # noqa: E402


def qml(body, root="Item", rid="root", head="import QtQuick\n"):
    rid_line = f"    id: {rid}\n" if rid else ""
    return f"{head}{root} {{\n{rid_line}{body}}}\n"


class Transform(unittest.TestCase):
    def test_reads_go_through_the_root_id(self):
        out = T.transform(qml("    Rectangle { color: theme.surface }\n    property int r: theme.radius\n"))
        self.assertIn("    readonly property Theme th: theme\n", out)
        self.assertIn("color: root.th.surface", out)
        self.assertIn("property int r: root.th.radius", out)
        self.assertNotRegex(T.code_only(out), r"(?<![\w.$])theme\.")

    def test_the_alias_goes_after_the_root_id(self):
        lines = T.transform(qml("    color: theme.surface\n", root="Rectangle")).split("\n")
        i = lines.index("    id: root")
        self.assertEqual(lines[i + 2], "    readonly property Theme th: theme")

    def test_the_root_id_is_the_files_own(self):
        out = T.transform(qml("    color: theme.surface\n", root="Rectangle", rid="badge"))
        self.assertIn("color: badge.th.surface", out)

    def test_a_root_without_an_id_gets_root(self):
        out = T.transform(qml("    color: theme.surface\n", root="Rectangle", rid=None))
        self.assertIn("    id: root\n", out)
        self.assertIn("color: root.th.surface", out)

    def test_theme_passed_on_is_typed_too(self):
        out = T.transform(qml("    color: theme.surface\n    Child { th: theme }\n    function f() { g(theme, 1) }\n"))
        self.assertIn("Child { th: root.th }", out)
        self.assertIn("g(root.th, 1)", out)
        self.assertIn("    readonly property Theme th: theme\n", out)  # not root.th: itself

    def test_keys_and_shorthand_are_left(self):
        out = T.transform(
            qml("    color: theme.surface\n    property var o: ({ theme: 1 })\n    property var p: ({ a, theme })\n")
        )
        self.assertIn("({ theme: 1 })", out)
        self.assertIn("({ a, theme })", out)

    def test_comments_strings_and_regexes_are_left(self):
        src = qml(
            "    color: theme.surface\n"
            "    // theme.text in a comment\n"
            '    property string s: "theme.text"\n'
            "    property string h: x.replace(/<a href=\"([^\"]*)\">/g, 'c:' + theme.link)\n"
            "    property real d: width / 2 + theme.radius / 2\n"
        )
        out = T.transform(src)
        self.assertIn("// theme.text in a comment", out)
        self.assertIn('"theme.text"', out)
        self.assertIn("'c:' + root.th.link)", out)
        self.assertIn("width / 2 + root.th.radius / 2", out)

    def test_qualified_and_own_names_are_left(self):
        out = T.transform(qml("    color: theme.surface\n    property color c: other.theme.text\n"))
        self.assertIn("other.theme.text", out)

    def test_an_existing_alias_is_reused_and_retyped(self):
        out = T.transform(qml("    readonly property var th: theme\n    color: theme.surface\n", root="Rectangle"))
        self.assertEqual(out.count("property Theme th: theme"), 1)
        self.assertNotIn("property var th", out)
        self.assertIn("color: root.th.surface", out)

    def test_a_root_th_for_something_else_uses_thm(self):
        out = T.transform(qml("    property int th: 3\n    color: theme.surface\n", root="Rectangle"))
        self.assertIn("readonly property Theme thm: theme", out)
        self.assertIn("color: root.thm.surface", out)

    def test_holders_are_retyped(self):
        out = T.transform(qml("    readonly property QtObject appTheme: theme\n    id2: 1\n"))
        self.assertIn("readonly property Theme appTheme: theme", out)

    def test_the_window_that_owns_the_theme_is_left(self):
        src = "import QtQuick\nWindow {\n    Theme { id: theme }\n    color: theme.surface\n}\n"
        self.assertEqual(T.transform(src), src)

    def test_a_file_without_theme_reads_is_left(self):
        src = qml("    color: \"red\"\n")
        self.assertEqual(T.transform(src), src)

    def test_an_inherited_alias_is_read_not_added(self):
        out = T.transform(qml("    color: theme.surface\n", root="Base"), {"Base": "th"})
        self.assertIn("color: root.th.surface", out)
        self.assertNotIn("property Theme", out)

    def test_an_inline_component_gets_its_own_alias(self):
        # (another file may make it, where this file's root isn't there)
        src = qml(
            "    color: theme.surface\n"
            "    component RowItem: Rectangle {\n"
            "        color: theme.text\n"
            "        Text { color: theme.textStrong }\n"
            "    }\n"
        )
        out = T.transform(src)
        self.assertIn("    component RowItem: Rectangle {\n        id: rowItem\n", out)
        self.assertIn("        readonly property Theme th: theme\n", out)
        self.assertIn("color: rowItem.th.text", out)
        self.assertIn("Text { color: rowItem.th.textStrong }", out)
        self.assertIn("    color: root.th.surface", out)
        self.assertEqual(out.count("property Theme th: theme"), 2)  # neither alias rewritten
        self.assertEqual(T.transform(out), out)

    def test_an_inline_component_keeps_its_own_id(self):
        src = qml(
            "    component C: Rectangle {\n        id: root\n        color: theme.text\n    }\n"
            "    width: theme.radius\n"
        )
        out = T.transform(src)
        self.assertIn("        id: root\n        /// The window", out)
        self.assertIn("        color: root.th.text", out)
        self.assertIn("    width: root.th.radius", out)

    def test_nested_inline_components_each_get_one(self):
        src = qml(
            "    component Outer: Item {\n"
            "        width: theme.radius\n"
            "        component Inner: Rectangle {\n"
            "            color: theme.text\n"
            "        }\n"
            "    }\n"
        )
        out = T.transform(src)
        self.assertIn("width: outer.th.radius", out)
        self.assertIn("color: inner.th.text", out)
        self.assertNotIn("root.th", out)  # (the root reads nothing)

    def test_an_inline_component_with_no_theme_is_left(self):
        src = qml("    color: theme.surface\n    component C: Item {\n        width: 3\n    }\n")
        out = T.transform(src)
        self.assertIn("    component C: Item {\n        width: 3\n    }", out)

    def test_a_root_without_an_id_that_reads_an_outside_root_gets_self(self):
        out = T.transform(qml("    color: theme.surface\n    width: root.width\n", rid=None))
        self.assertIn("    id: self\n", out)
        self.assertIn("color: self.th.surface", out)
        self.assertIn("width: root.width", out)

    def test_a_js_object_key_named_id_is_no_id(self):
        out = T.transform(qml("    color: theme.surface\n    function f() { g({ id: root.chatId }) }\n"))
        self.assertIn("color: root.th.surface", out)

    def test_typed_output_is_stable(self):
        out = T.transform(qml("    color: theme.surface\n    Child { th: theme }\n"))
        self.assertEqual(T.transform(out), out)


class Refusals(unittest.TestCase):
    def check(self, src, why):
        with self.assertRaises(T.Skip) as e:
            T.transform(src)
        self.assertIn(why, str(e.exception))

    def test_a_js_variable_named_like_the_root_id(self):
        src = qml("    color: theme.surface\n    function f() { const root = 1; return root }\n")
        self.check(src, "JS variable or parameter is named root")

    def test_a_parameter_named_like_the_root_id(self):
        src = qml("    color: theme.surface\n    function f(a, root) { return a }\n")
        self.check(src, "JS variable or parameter is named root")

    def test_an_arrow_parameter_named_like_the_root_id(self):
        self.check(qml("    color: theme.surface\n    property var f: xs.map(root => root.x)\n"), "named root")

    def test_another_objects_id(self):
        src = qml("    color: theme.surface\n    Item { id: badge }\n", rid="badge")
        self.check(src, "another object's id is badge")

    def test_a_one_line_inline_component_reading_the_theme(self):
        src = qml("    color: theme.surface\n    component C: Item { width: theme.radius }\n")
        self.check(src, "an inline component on one line")

    def test_no_root_id_and_both_root_and_self_read_from_outside(self):
        src = qml("    color: theme.surface\n    width: root.width + self.x\n", rid=None)
        self.check(src, "already reads a `self` from outside")

    def test_a_nested_property_named_theme_that_reads_none_inside(self):
        src = qml(
            "    color: theme.surface\n"
            "    QtObject {\n        readonly property string theme: \"dark\"\n        signal s()\n    }\n"
        )
        out = T.transform(src)
        self.assertIn("color: root.th.surface", out)
        self.assertIn('readonly property string theme: "dark"', out)
        bad = qml(
            "    color: theme.surface\n"
            "    QtObject {\n        readonly property var theme: x\n        property int r: theme.radius\n    }\n"
        )
        self.check(bad, "its object reads `theme`")
        # its own theme passed on as a value would become the window's too (`return root.th`)
        passed = qml(
            "    color: theme.surface\n"
            "    QtObject {\n        readonly property string theme: \"dark\"\n"
            "        function currentTheme() { return theme }\n    }\n"
        )
        self.check(passed, "its object reads `theme`")
        declared = qml("    color: theme.surface\n    QtObject {\n        property string theme\n    }\n")
        self.assertIn("color: root.th.surface", T.transform(declared))

    def test_a_property_named_theme(self):
        self.check(qml("    required property var theme\n    color: theme.surface\n"), "property named theme")

    def test_a_js_variable_named_theme(self):
        src = qml("    color: theme.surface\n    function f() { const theme = g(); return theme.x }\n")
        self.check(src, "named theme")



class Check(unittest.TestCase):
    """--check against the untyped list (lint.sh qml)."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        d = self.dir.name
        self.qml = os.path.join(d, "desktop", "qml")
        os.makedirs(self.qml)
        os.makedirs(os.path.join(d, "tools", "qml"))
        self.untyped = os.path.join(d, "tools", "qml", "theme-untyped.txt")
        for name, attr in (("ROOT", d), ("QML", self.qml), ("UNTYPED", self.untyped)):
            old = getattr(T, name)
            setattr(T, name, attr)
            self.addCleanup(setattr, T, name, old)

    def write(self, name, text):
        with open(os.path.join(self.qml, name), "w", encoding="utf-8") as f:
            f.write(text)

    def listed(self, *names):
        with open(self.untyped, "w", encoding="utf-8") as f:
            f.write("# header\n" + "".join(f"desktop/qml/{n}\n" for n in names))

    def run_check(self):
        with contextlib.redirect_stdout(io.StringIO()):
            return T.main(["--check"])

    def test_a_typed_tree_passes(self):
        self.write("A.qml", T.transform(qml("    color: theme.surface\n")))
        self.listed()
        self.assertEqual(self.run_check(), 0)

    def test_a_bare_read_in_an_unlisted_file_fails(self):
        self.write("A.qml", T.transform(qml("    color: theme.surface\n")) + "// \n")
        self.write("B.qml", qml("    color: theme.surface\n"))
        self.listed()
        self.assertEqual(self.run_check(), 1)

    def test_a_listed_untyped_file_passes(self):
        self.write("B.qml", qml("    color: theme.surface\n"))
        self.listed("B.qml")
        self.assertEqual(self.run_check(), 0)

    def test_a_listed_file_that_is_typed_fails(self):
        self.write("B.qml", T.transform(qml("    color: theme.surface\n")))
        self.listed("B.qml")
        self.assertEqual(self.run_check(), 1)

    def test_an_unlisted_file_it_cant_type_fails(self):
        self.write("C.qml", qml("    required property var theme\n    color: theme.surface\n"))
        self.listed()
        self.assertEqual(self.run_check(), 1)

    def test_the_message_says_what_to_run(self):
        self.write("B.qml", qml("    color: theme.surface\n"))
        self.listed()
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(T.main(["--check"]), 1)
        self.assertIn("::error file=desktop/qml/B.qml::", out.getvalue())
        self.assertIn("`python3 tools/qml/type_theme.py desktop/qml/B.qml`", out.getvalue())

    def test_check_changes_nothing(self):
        src = qml("    color: theme.surface\n")
        self.write("B.qml", src)
        self.listed()
        self.run_check()
        with open(os.path.join(self.qml, "B.qml"), encoding="utf-8") as f:
            self.assertEqual(f.read(), src)


if __name__ == "__main__":
    unittest.main()
