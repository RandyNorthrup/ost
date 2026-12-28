# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Tests for tools/lint/qml_accumulator.py (TASK-1372), with this machine's
qmlcachegen: what crashes Qt before 6.12 is found, what doesn't isn't, and a
dump it can't read is a finding."""

import os
import stat
import tempfile
import unittest

try:
    import qml_accumulator as qa
except ImportError:
    from tools.lint import qml_accumulator as qa

# (Each crashed qmltestrunner 6.10.2 and 6.11.2 with QV4_MM_AGGRESSIVE_GC=1.)
BAD = """import QtQml
QtObject {
    id: root
    property var marks: ({})
    property var posts: []
    function block(ids) {
        root.marks = ({})
        for (const id of ids) root.posts.find(p => p.id === id)
    }
    function round(at) {
        for (let x = 0; x < 9; x++) {
            const ring = at.find(r => x >= r.left)
            if (ring) ring.to = x
        }
    }
}
"""
# (The same with the closures in functions of their own, and an element set.)
GOOD = """import QtQml
QtObject {
    id: root
    property var marks: ({})
    property var posts: []
    function postOf(id) { return root.posts.find(p => p.id === id) }
    function block(ids) {
        root.marks = ({})
        for (const id of ids) postOf(id)
    }
    function element(at) {
        const hidden = []
        for (let c = 0; c < 7; c++) hidden[c] = at.filter(b => b.from <= c).length
        return hidden
    }
}
"""


class Accumulator(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = folder.name

    def check(self, text):
        self.path = os.path.join(self.folder, "A.qml")
        with open(self.path, "w", encoding="utf-8") as f:
            f.write(text)
        return qa.check(self.path)

    def test_a_set_then_a_block_a_closure_uses_is_found(self):
        _, found = self.check(BAD)
        self.assertEqual([m.split(": ")[0] for m in found], [self.path + ":7", self.path + ":13"])
        self.assertIn("QTBUG-151325", found[0])
        self.assertIn("the block at line 8,", found[0])
        self.assertIn("a function of its own", found[0])

    def test_closures_on_their_own_and_element_sets_are_not(self):
        count, found = self.check(GOOD)
        self.assertEqual(found, [])
        self.assertGreaterEqual(count, 5)

    def with_tool(self, script):
        tool = os.path.join(self.folder, "qmlcachegen")
        with open(tool, "w", encoding="utf-8") as f:
            f.write("#!/bin/sh\n" + script)
        os.chmod(tool, stat.S_IRWXU)
        was = os.environ.get("QMLCACHEGEN")
        os.environ["QMLCACHEGEN"] = tool
        self.addCleanup(lambda: os.environ.pop("QMLCACHEGEN") if was is None else os.environ.update(QMLCACHEGEN=was))
        return self.check(GOOD)[1]

    def test_no_bytecode_is_a_finding(self):
        self.assertIn("0 functions in qmlcachegen's bytecode, at least 3", self.with_tool("exit 0\n")[0])

    def test_another_form_of_bytecode_is_a_finding(self):
        dump = "for i in 1 2 3; do echo '=== Bytecode for \"f\" strict' >&2; echo '  LoadReg r1 @0' >&2; done\n"
        self.assertIn("can't read qmlcachegen's bytecode", self.with_tool(dump)[0])

    def test_a_file_that_does_not_compile_is_a_finding(self):
        _, found = self.check("import QtQml\nQtObject { function f( }\n")
        self.assertIn("qmlcachegen failed", found[0])


if __name__ == "__main__":
    unittest.main()
