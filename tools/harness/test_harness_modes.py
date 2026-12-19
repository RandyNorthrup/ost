#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Tests for tools/harness/harness_modes.py (TASK-0866): which blocks the
split moves and where, byte for byte; the flags each mode file runs for;
HarnessModes.qml; and what the check refuses.

    python3 -m unittest tools/harness/test_harness_modes.py
"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness_modes as hm  # noqa: E402

TIMERS = """// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "web_auth.mjs" as WebAuth
import "overlap_check.mjs" as OverlapCheck
QtObject {
    id: harness
    readonly property bool editTest: Qt.application.arguments.indexOf("--edit-test") >= 0
    function helper() { shared.restart() }
    property list<QtObject> timers: [

    // A shared timer: the helper above uses its id.
    Timer {
        id: shared
        running: Qt.application.arguments.indexOf("--shared-test") >= 0
        interval: 100
    },

    // A connection with no flag of its own.
    Connections {
        target: window
        function onClosing() { console.warn("closing") }
    },

    // --edit-test: edits a message.
    Timer {
        running: Qt.application.arguments.indexOf("--edit-test") >= 0 && backend.signedIn
        interval: 3000
        onTriggered: console.warn("EDIT", OverlapCheck.x)
    },

    // --edit-test, the second step.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--edit-test")) && backend.signedIn
        interval: 500
    },

    // --who=<name>: a property of its own read from its flag.
    Timer {
        readonly property string who: (Qt.application.arguments.find(a => a.startsWith("--who=")) || "").slice(6)
        running: who.length > 0 && backend.signedIn
        interval: 100
    },

    // --odd-test: runs when its flag is absent, so in every run.
    Timer {
        running: Qt.application.arguments.indexOf("--odd-test") < 0 && backend.signedIn
        interval: 100
    },

    // --done-test: a handler that runs without the flag.
    Timer {
        running: Qt.application.arguments.indexOf("--done-test") >= 0
        Component.onCompleted: console.warn("made")
        WebEngineView { visible: false }
    }
    ]
}
"""


def split(qml):
    """hm.split, then the "// always: <why>" line the check wants under each
    always file's harness-flags (the fixture's --odd-test and --done-test
    run without their flags on purpose)."""
    out = hm.split(qml)
    for n in os.listdir(qml):
        if n.startswith(hm.PREFIX):
            path = os.path.join(qml, n)
            with open(path) as f:
                text = f.read()
            if "// harness-flags: always\n" in text and "// always: " not in text:
                with open(path, "w") as f:
                    f.write(
                        text.replace(
                            "// harness-flags: always\n", "// harness-flags: always\n// always: the fixture's\n"
                        )
                    )
    return out


class Split(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.qml = self.tmp.name
        with open(os.path.join(self.qml, hm.TIMERS), "w") as f:
            f.write(TIMERS)

    def tearDown(self):
        self.tmp.cleanup()

    def read(self, name):
        with open(os.path.join(self.qml, name)) as f:
            return f.read()

    def files(self):
        return sorted(n for n in os.listdir(self.qml) if n.startswith(hm.PREFIX))

    def test_moves_the_mode_blocks_and_keeps_the_shared_ones(self):
        moved, groups = split(self.qml)
        self.assertEqual((moved, groups), (5, 4))
        self.assertEqual(
            self.files(),
            [
                "HarnessMode_done_test.qml",
                "HarnessMode_edit_test.qml",
                "HarnessMode_odd_test.qml",
                "HarnessMode_who.qml",
            ],
        )
        timers = self.read(hm.TIMERS)
        self.assertIn("id: shared", timers)
        self.assertIn("function onClosing()", timers)
        self.assertNotIn("EDIT", timers)
        # the header is untouched, and the last kept block has no comma
        self.assertTrue(timers.startswith(TIMERS[: TIMERS.index(hm.LIST_START)]))
        self.assertIn('console.warn("closing") }\n    }\n    ]\n}', timers)

    def test_blocks_move_byte_for_byte(self):
        split(self.qml)
        edit = self.read("HarnessMode_edit_test.qml")
        part = TIMERS[TIMERS.index("    // --edit-test: edits") : TIMERS.index("    // --who=")].rstrip()
        self.assertIn(part.rstrip(","), edit)
        self.assertIn("    property list<QtObject> timers: [\n\n    // --edit-test: edits", edit)

    def test_flags_and_imports_per_file(self):
        split(self.qml)
        self.assertIn("// harness-flags: --edit-test\n", self.read("HarnessMode_edit_test.qml"))
        self.assertIn("// harness-flags: --who\n", self.read("HarnessMode_who.qml"))
        self.assertIn("// harness-flags: always\n", self.read("HarnessMode_odd_test.qml"))
        self.assertIn("// harness-flags: always\n", self.read("HarnessMode_done_test.qml"))
        edit = self.read("HarnessMode_edit_test.qml")
        self.assertIn('import "overlap_check.mjs" as OverlapCheck', edit)
        self.assertNotIn("web_auth.mjs", edit)
        self.assertIn("import QtWebEngine", self.read("HarnessMode_done_test.qml"))
        self.assertNotIn("import QtWebEngine", edit)

    def test_the_list_of_modes(self):
        split(self.qml)
        modes = self.read(hm.MODES)
        self.assertIn('["HarnessMode_edit_test.qml", ["--edit-test"]],', modes)
        self.assertIn('["HarnessMode_odd_test.qml", []],', modes)
        self.assertEqual(modes, hm.manifest(self.qml))

    def test_split_again_changes_nothing_and_the_check_passes(self):
        split(self.qml)
        before = {n: self.read(n) for n in os.listdir(self.qml)}
        self.assertEqual(split(self.qml), (0, 0))
        self.assertEqual({n: self.read(n) for n in os.listdir(self.qml)}, before)
        self.assertEqual(hm.check(self.qml), [])

    def test_a_new_block_in_harness_timers_is_refused_then_moved_to_its_file(self):
        split(self.qml)
        timers = self.read(hm.TIMERS)
        new = (
            "    },\n\n    // --edit-test, a third step added later.\n    Timer {\n"
            '        running: Qt.application.arguments.indexOf("--edit-test") >= 0\n'
            "        interval: 9\n    }\n    ]\n}"
        )
        with open(os.path.join(self.qml, hm.TIMERS), "w") as f:
            f.write(timers.replace("    }\n    ]\n}", new))
        problems = hm.check(self.qml)
        self.assertEqual(len(problems), 1)
        self.assertIn("HarnessMode_edit_test.qml", problems[0])
        self.assertIn("harness_modes.py split", problems[0])
        split(self.qml)
        self.assertEqual(hm.check(self.qml), [])
        edit = self.read("HarnessMode_edit_test.qml")
        self.assertIn("interval: 9", edit)
        self.assertIn("        interval: 500\n    },\n\n    // --edit-test, a third step", edit)

    def test_check_finds_a_stale_list_and_a_flag_the_file_doesnt_name(self):
        split(self.qml)
        path = os.path.join(self.qml, "HarnessMode_who.qml")
        with open(path) as f:
            text = f.read()
        with open(path, "w") as f:
            f.write(text.replace("// harness-flags: --who", "// harness-flags: --someone-else"))
        problems = hm.check(self.qml)
        self.assertTrue(any("doesn't name" in p for p in problems), problems)
        self.assertTrue(any("isn't up to date" in p for p in problems), problems)
        hm.main(["write", "--qml", self.qml])
        self.assertFalse(any("isn't up to date" in p for p in hm.check(self.qml)))

    def test_a_file_without_its_flags_line(self):
        split(self.qml)
        path = os.path.join(self.qml, "HarnessMode_who.qml")
        with open(path) as f:
            text = f.read()
        with open(path, "w") as f:
            f.write(text.replace("// harness-flags: --who\n", ""))
        self.assertTrue(any("no '// harness-flags" in p for p in hm.check(self.qml)))


class Incremental(unittest.TestCase):
    """split and port after the first split (Codex's review of #719)."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.qml = self.tmp.name
        with open(os.path.join(self.qml, hm.TIMERS), "w") as f:
            f.write(TIMERS)
        split(self.qml)

    def tearDown(self):
        self.tmp.cleanup()

    def read(self, name):
        with open(os.path.join(self.qml, name)) as f:
            return f.read()

    def add_to_timers(self, block):
        timers = self.read(hm.TIMERS)
        with open(os.path.join(self.qml, hm.TIMERS), "w") as f:
            f.write(timers.replace("    }\n    ]\n}", "    },\n\n" + block + "\n    ]\n}"))

    def test_a_block_appended_to_a_mode_file_brings_its_imports(self):
        self.add_to_timers(
            "    // --edit-test, a step that watches the WebAuthn dialog.\n    Timer {\n"
            '        running: Qt.application.arguments.indexOf("--edit-test") >= 0\n'
            "        onTriggered: WebAuth.watch(d => console.warn(d))\n    }"
        )
        split(self.qml)
        edit = self.read("HarnessMode_edit_test.qml")
        self.assertIn('import "web_auth.mjs" as WebAuth', edit)
        self.assertIn("WebAuth.watch", edit)
        self.assertEqual(hm.check(self.qml), [])

    def test_a_block_whose_id_another_mode_uses_goes_back_to_harness_timers(self):
        self.add_to_timers(
            "    // --solo-test: has an id.\n    Timer {\n        id: soloTimer\n"
            '        running: Qt.application.arguments.indexOf("--solo-test") >= 0\n    }'
        )
        split(self.qml)
        self.assertIn("id: soloTimer", self.read("HarnessMode_solo_test.qml"))
        self.add_to_timers(
            "    // --user-test: restarts the other mode's timer.\n    Timer {\n"
            '        running: Qt.application.arguments.indexOf("--user-test") >= 0\n'
            "        onTriggered: soloTimer.restart()\n    }"
        )
        self.assertTrue(any("can't see each other's ids" in p for p in hm.check(self.qml)))
        split(self.qml)
        self.assertIn("id: soloTimer", self.read(hm.TIMERS))
        self.assertFalse(os.path.exists(os.path.join(self.qml, "HarnessMode_solo_test.qml")))
        self.assertIn("soloTimer.restart()", self.read("HarnessMode_user_test.qml"))
        self.assertEqual(hm.check(self.qml), [])

    def test_a_mode_file_using_another_files_id_fails_the_check(self):
        path = os.path.join(self.qml, "HarnessMode_who.qml")
        with open(path) as f:
            text = f.read()
        with open(path, "w") as f:
            f.write(text.replace("interval: 100", "interval: 100\n        id: whoTimer"))
        edit = os.path.join(self.qml, "HarnessMode_edit_test.qml")
        with open(edit) as f:
            text = f.read()
        with open(edit, "w") as f:
            f.write(text.replace("interval: 500", "interval: 500\n        onTriggered: whoTimer.stop()"))
        self.assertTrue(any("can't see each other's ids" in p for p in hm.check(self.qml)))

    def test_port_recomputes_a_mode_files_flags(self):
        base = TIMERS
        mine = TIMERS.replace(
            'running: Qt.application.arguments.indexOf("--edit-test") >= 0 && backend.signedIn',
            'running: (Qt.application.arguments.indexOf("--edit-test") >= 0 || '
            'Qt.application.arguments.indexOf("--new-test") >= 0) && backend.signedIn',
        )
        self.assertEqual(hm.port(self.qml, base, mine), [])
        self.assertIn("// harness-flags: --edit-test --new-test\n", self.read("HarnessMode_edit_test.qml"))
        self.assertIn('["HarnessMode_edit_test.qml", ["--edit-test", "--new-test"]],', self.read(hm.MODES))
        self.assertEqual(hm.check(self.qml), [])

    def test_port_removes_a_mode_file_whose_last_block_goes(self):
        start = TIMERS.index("    // --who=<name>")
        end = TIMERS.index("    // --odd-test")
        self.assertEqual(hm.port(self.qml, TIMERS, TIMERS[:start] + TIMERS[end:]), [])
        self.assertFalse(os.path.exists(os.path.join(self.qml, "HarnessMode_who.qml")))
        self.assertNotIn("HarnessMode_who.qml", self.read(hm.MODES))
        self.assertEqual(hm.check(self.qml), [])

    def main_edits(self, name, old, new):
        """An edit main made to a mode file after the split (and after BASE)."""
        path = os.path.join(self.qml, name)
        text = self.read(name)
        self.assertEqual(text.count(old), 1)
        with open(path, "w") as f:
            f.write(text.replace(old, new))

    def test_port_merges_a_block_main_edited_too(self):
        # #425 (2026-12-18): it edited --link-preview-test's Timer, which main
        # had edited elsewhere since; the two edits merge line by line, as git
        # merged them before the split, and the block stays one block.
        self.main_edits(
            "HarnessMode_edit_test.qml", "// --edit-test: edits a message.", "// --edit-test: edits a message (main)."
        )
        mine = TIMERS.replace('console.warn("EDIT", OverlapCheck.x)', 'console.warn("EDITED", OverlapCheck.x)')
        self.assertEqual(hm.port(self.qml, TIMERS, mine), [])
        text = self.read("HarnessMode_edit_test.qml")
        self.assertEqual(text.count("// --edit-test: edits a message (main)."), 1)
        self.assertEqual(text.count('console.warn("EDITED", OverlapCheck.x)'), 1)
        self.assertNotIn('console.warn("EDIT",', text)
        self.assertEqual(text.count('indexOf("--edit-test") >= 0 && backend.signedIn'), 1)
        self.assertNotIn("EDITED", self.read(hm.TIMERS))
        self.assertEqual(hm.check(self.qml), [])

    def test_port_marks_a_clash_in_a_block_main_edited_too(self):
        self.main_edits("HarnessMode_edit_test.qml", "interval: 3000", "interval: 4000")
        mine = TIMERS.replace("interval: 3000", "interval: 5000")
        notes = hm.port(self.qml, TIMERS, mine)
        self.assertEqual(len(notes), 1)
        self.assertIn("1 conflict(s) in a block this change and main both edited", notes[0])
        self.assertIn("HarnessMode_edit_test.qml", notes[0])
        text = self.read("HarnessMode_edit_test.qml")
        self.assertEqual(text.count("<<<<<<< main (split)"), 1)
        self.assertIn("interval: 4000\n=======\n        interval: 5000\n>>>>>>> this change", text)
        self.assertEqual(text.count('console.warn("EDIT", OverlapCheck.x)'), 1)
        self.assertNotIn("interval: 5000", self.read(hm.TIMERS))

    def test_port_keeps_a_block_main_edited_that_this_change_removed(self):
        self.main_edits("HarnessMode_edit_test.qml", "interval: 3000", "interval: 4000")
        start = TIMERS.index("    // --edit-test: edits a message.")
        end = TIMERS.index("    // --edit-test, the second step.")
        notes = hm.port(self.qml, TIMERS, TIMERS[:start] + TIMERS[end:])
        self.assertEqual(len(notes), 1)
        self.assertIn("a block this change removed was edited on main since", notes[0])
        self.assertIn("interval: 4000", self.read("HarnessMode_edit_test.qml"))
        self.assertEqual(hm.check(self.qml), [])

    def test_port_pairs_an_edited_block_next_to_an_added_one(self):
        # The change adds a block just before one it edits (and main edited
        # that one too): the edit still goes with its own block.
        self.main_edits(
            "HarnessMode_edit_test.qml", "// --edit-test: edits a message.", "// --edit-test: edits a message (main)."
        )
        new_block = (
            "    // --new-test: a mode of its own.\n    Timer {\n"
            '        running: Qt.application.arguments.indexOf("--new-test") >= 0\n'
            "        interval: 100\n    },\n\n"
        )
        at = TIMERS.index("    // --edit-test: edits a message.")
        mine = TIMERS[:at] + new_block + TIMERS[at:]
        mine = mine.replace('console.warn("EDIT", OverlapCheck.x)', 'console.warn("EDITED", OverlapCheck.x)')
        self.assertEqual(hm.port(self.qml, TIMERS, mine), [])
        text = self.read("HarnessMode_edit_test.qml")
        self.assertEqual(text.count("// --edit-test: edits a message (main)."), 1)
        self.assertEqual(text.count('console.warn("EDITED", OverlapCheck.x)'), 1)
        self.assertNotIn("--new-test", text)
        self.assertIn('indexOf("--new-test") >= 0', self.read("HarnessMode_new_test.qml"))
        self.assertEqual(hm.check(self.qml), [])

    def two_like_blocks(self, a, b):
        """BASE: TIMERS plus two blocks that differ only in their flags/comment
        and interval (a's 100, b's 200), split as main's tree."""

        def block(flag, note, interval):
            return (
                f"    // {flag}: {note}.\n    Timer {{\n"
                f'        running: Qt.application.arguments.indexOf("{flag}") >= 0 && backend.signedIn\n'
                f"        interval: {interval}\n        repeat: true\n        property int step: 0\n"
                f'        onTriggered: {{ step++; console.warn("STEP", step) }}\n    }}'
            )

        base = TIMERS.replace(
            "    }\n    ]\n}",
            "    },\n\n" + block(a[0], a[1], 100) + ",\n\n" + block(b[0], b[1], 200) + "\n    ]\n}",
        )
        with open(os.path.join(self.qml, hm.TIMERS), "w") as f:
            f.write(base)
        for n in os.listdir(self.qml):
            if n.startswith(hm.PREFIX):
                os.remove(os.path.join(self.qml, n))
        split(self.qml)
        return base

    def main_removes(self, name, text):
        path = os.path.join(self.qml, name)
        cur = self.read(name)
        start = cur.index(text)
        end = cur.index("    }", start) + len("    }")
        rest = cur[:start].rstrip().rstrip(",") + "\n" + cur[end:].lstrip(",\n")
        with open(path, "w") as f:
            f.write(rest)

    def test_port_wont_move_an_edit_to_a_similar_block_of_another_mode(self):
        # Codex on #736: main removed --alpha-test's timer and edited
        # --beta-test's (the same boilerplate); this change edited alpha's.
        # Beta mustn't get alpha's edit: a note, and beta stays main's.
        base = self.two_like_blocks(("--alpha-test", "alpha"), ("--beta-test", "beta"))
        os.remove(os.path.join(self.qml, "HarnessMode_alpha_test.qml"))
        hm.write_if_changed(os.path.join(self.qml, hm.MODES), hm.manifest(self.qml))
        self.main_edits("HarnessMode_beta_test.qml", "// --beta-test: beta.", "// --beta-test: beta, edited on main.")
        mine = base.replace("interval: 100", "interval: 150")
        notes = hm.port(self.qml, base, mine)
        self.assertEqual(len(notes), 1)
        self.assertIn("isn't in the tree any more", notes[0])
        beta = self.read("HarnessMode_beta_test.qml")
        self.assertIn("interval: 200", beta)
        self.assertNotIn("interval: 150", beta)

    def test_port_wont_move_an_edit_to_a_sibling_block_of_the_same_mode(self):
        # The same with two timers of one mode: main removed the first and
        # edited the second; this change's edit of the first stays out of it.
        base = self.two_like_blocks(("--gamma-test", "one"), ("--gamma-test", "two"))
        self.main_removes("HarnessMode_gamma_test.qml", "    // --gamma-test: one.")
        self.main_edits("HarnessMode_gamma_test.qml", "// --gamma-test: two.", "// --gamma-test: two, edited on main.")
        mine = base.replace("interval: 100", "interval: 150")
        notes = hm.port(self.qml, base, mine)
        self.assertEqual(len(notes), 1)
        self.assertIn("isn't in the tree any more", notes[0])
        text = self.read("HarnessMode_gamma_test.qml")
        self.assertEqual(text.count("interval: 200"), 1)
        self.assertIn("// --gamma-test: two, edited on main.", text)

    def test_port_pairs_old_and_new_blocks_of_the_same_mode_only(self):
        # Codex on #736: this change edits --alpha-test's timer a lot (so it
        # is more like beta's, which changes a little) and adds a third timer;
        # main edited alpha's handler. Alpha's edits (main's and this change's) stay in alpha;
        # beta gets only its own.
        base = self.two_like_blocks(("--alpha-test", "alpha"), ("--beta-test", "beta"))
        self.main_edits("HarnessMode_alpha_test.qml", 'console.warn("STEP", step)', 'console.warn("ALPHA", step)')
        at = base.index("    // --beta-test: beta.")
        alpha, rest = base[:at], base[at:]
        alpha = alpha.replace("// --alpha-test: alpha.", "// --alpha-test: alpha, reworked.")
        alpha = alpha.replace("interval: 100\n        repeat: true", "interval: 150\n        repeat: false")
        alpha = alpha.replace(
            'indexOf("--alpha-test") >= 0 && backend.signedIn',
            'indexOf("--alpha-test") >= 0 && backend.signedIn && !busy',
        )
        rest = rest.replace("interval: 200", "interval: 250")
        rest = rest.replace(
            "    }\n    ]\n}",
            "    },\n\n    // --delta-test: a new mode.\n    Timer {\n"
            '        running: Qt.application.arguments.indexOf("--delta-test") >= 0\n'
            "        interval: 100\n    }\n    ]\n}",
        )
        self.assertEqual(hm.port(self.qml, base, alpha + rest), [])
        a, b = self.read("HarnessMode_alpha_test.qml"), self.read("HarnessMode_beta_test.qml")
        self.assertIn('console.warn("ALPHA", step)', a)
        self.assertIn("interval: 150\n        repeat: false", a)
        self.assertIn("// --alpha-test: alpha, reworked.", a)
        self.assertIn("&& !busy", a)
        self.assertNotIn("!busy", b)
        self.assertNotIn("ALPHA", b)
        self.assertIn("interval: 250\n        repeat: true", b)
        self.assertIn('indexOf("--delta-test") >= 0', self.read("HarnessMode_delta_test.qml"))
        self.assertEqual(hm.check(self.qml), [])

    def test_port_keeps_an_import_the_split_dropped(self):
        imp = 'import "calendar_place.mjs" as CalPlace'
        base = TIMERS.replace('import "web_auth.mjs" as WebAuth', imp + '\nimport "web_auth.mjs" as WebAuth')
        mine = base.replace(
            "    }\n    ]\n}",
            "    },\n\n    // --new-test: uses a module only the old file imported.\n    Timer {\n"
            '        running: Qt.application.arguments.indexOf("--new-test") >= 0\n'
            "        onTriggered: CalPlace.newToken()\n    }\n    ]\n}",
        )
        self.assertNotIn(imp, self.read(hm.TIMERS))
        self.assertEqual(hm.port(self.qml, base, mine), [])
        self.assertIn(imp, self.read("HarnessMode_new_test.qml"))
        self.assertEqual(hm.check(self.qml), [])

    def test_the_check_finds_a_known_module_used_without_its_import(self):
        path = os.path.join(self.qml, "HarnessMode_edit_test.qml")
        with open(path) as f:
            text = f.read()
        with open(path, "w") as f:
            f.write(text.replace("interval: 500", "interval: 500\n        onTriggered: CalPlace.newToken()"))
        self.assertTrue(any("calendar_place.mjs" in p for p in hm.check(self.qml)))

    def test_the_check_wants_every_flag_a_block_runs_for(self):
        path = os.path.join(self.qml, "HarnessMode_edit_test.qml")
        with open(path) as f:
            text = f.read()
        with open(path, "w") as f:
            f.write(
                text.replace(
                    'running: Qt.application.arguments.indexOf("--edit-test") >= 0 && backend.signedIn',
                    'running: (Qt.application.arguments.indexOf("--edit-test") >= 0 || '
                    'Qt.application.arguments.indexOf("--new-test") >= 0) && backend.signedIn',
                )
            )
        self.assertTrue(any("--new-test, which its harness-flags line" in p for p in hm.check(self.qml)))


class Templates(unittest.TestCase):
    """Names used only inside a template literal's ${...} count (Codex)."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.qml = self.tmp.name

    def tearDown(self):
        self.tmp.cleanup()

    def test_strip_code_keeps_interpolations(self):
        self.assertEqual(hm.strip_code("console.warn(`EDIT ${OverlapCheck.x}`)"), "console.warn(` OverlapCheck.x `)")
        self.assertIn("D.e", hm.strip_code("f(`a ${b(`c ${D.e} f`)} g`)"))
        self.assertIn("K.y", hm.strip_code("x = `{ ${ {a: K.y}.a } }`"))
        self.assertNotIn("Q.z", hm.strip_code("x = 1 // `${Q.z}`"))
        self.assertNotIn("N", hm.strip_code('s = "${N.o}"'))

    def test_an_import_used_only_in_an_interpolation(self):
        with open(os.path.join(self.qml, hm.TIMERS), "w") as f:
            f.write(TIMERS.replace('console.warn("EDIT", OverlapCheck.x)', "console.warn(`EDIT ${OverlapCheck.x}`)"))
        split(self.qml)
        with open(os.path.join(self.qml, "HarnessMode_edit_test.qml")) as f:
            self.assertIn('import "overlap_check.mjs" as OverlapCheck', f.read())
        self.assertEqual(hm.check(self.qml), [])

    def test_an_id_used_only_in_an_interpolation_stays_shared(self):
        timers = TIMERS.replace(
            '        running: Qt.application.arguments.indexOf("--done-test") >= 0\n',
            '        id: doneTimer\n        running: Qt.application.arguments.indexOf("--done-test") >= 0\n',
        ).replace('console.warn("EDIT", OverlapCheck.x)', "console.warn(`EDIT ${doneTimer.running}`)")
        with open(os.path.join(self.qml, hm.TIMERS), "w") as f:
            f.write(timers)
        split(self.qml)
        with open(os.path.join(self.qml, hm.TIMERS)) as f:
            self.assertIn("id: doneTimer", f.read())
        self.assertEqual(hm.check(self.qml), [])


class Gating(unittest.TestCase):
    def gate(self, running, extra=""):
        lines = ["    Timer {", f"        running: {running}", extra, "    }"]
        return hm.Block(lines, 0, 0, len(lines), {}).gate

    def test_direct_flag_tests(self):
        a = "Qt.application.arguments"
        self.assertEqual(self.gate(f'{a}.indexOf("--x") >= 0 && backend.signedIn'), ["--x"])
        self.assertEqual(self.gate(f'{a}.some(a => a.startsWith("--x="))'), ["--x"])
        self.assertEqual(self.gate(f'{a}.some(a => a === "--x" || a.startsWith("--x="))'), ["--x"])
        self.assertEqual(self.gate(f'({a}.indexOf("--x") >= 0 || {a}.indexOf("--y") >= 0) && z'), ["--x", "--y"])

    def test_what_isnt_gated(self):
        a = "Qt.application.arguments"
        self.assertEqual(self.gate(f'{a}.indexOf("--x") < 0'), [])
        self.assertEqual(self.gate("harness.callTest && backend.signedIn"), [])
        self.assertEqual(self.gate("true"), [])
        self.assertEqual(self.gate(f'{a}.indexOf("--x") >= 0', "        Component.onCompleted: go()"), [])
        self.assertEqual(self.gate(f'{a}.indexOf("--x") >= 0', "        onIntervalChanged: go()"), [])

    # TASK-0889: the forms the 76 files made in every run used.
    def block(self, kind, *members, defs=None):
        lines = [f"    {kind} {{", *[f"        {m}" for m in members], "    }"]
        return hm.Block(lines, 0, 0, len(lines), defs or {}).gate

    def test_an_alias_of_the_arguments(self):
        self.assertEqual(
            self.block(
                "Timer", "readonly property var args: Qt.application.arguments", 'running: args.indexOf("--x") >= 0'
            ),
            ["--x"],
        )

    def test_a_property_read_from_a_flag(self):
        a = "Qt.application.arguments"
        find = f'({a}.find(a => a.startsWith("--x=")) || "")'
        for prop, test in [
            (f"readonly property string p: {find}.slice(4)", 'p !== ""'),
            (f'readonly property string p: {find}.slice("--x=".length).replace(/~/g, " ")', "p.length > 0"),
            (f'readonly property string p: ({find}.slice(4)).replace(/~/g, " ")', "p.length > 0"),
            (f'readonly property var p: {find}.slice(4).split(",").filter(s => s)', "p.length > 0"),
            (f'readonly property var p: {find}.slice(4).split(",")', 'p[0] !== ""'),
            (f'readonly property var p: {find}.slice(4).split("~")', "p.length >= 3"),
            (f'readonly property string p: {find}.split("=")[1] || ""', "p.length > 0"),
            (f'readonly property string p: {a}.find(a => a.startsWith("--x=")) || ""', 'p !== ""'),
            (f"readonly property string p: {find}.slice(4)", 'p.indexOf("https://") === 0'),
            (f'readonly property bool p: {a}.indexOf("--x") >= 0 || {a}.indexOf("--x2") >= 0', "p"),
            (f"property string p: {find}.slice(4)", "p.length > 0"),  # (writable: no id, only its own handlers)
        ]:
            with self.subTest(prop=prop, test=test):
                self.assertEqual(self.block("Timer", prop, f"running: {test} && backend.signedIn")[:1], ["--x"])

    def test_what_a_property_doesnt_gate(self):
        a = "Qt.application.arguments"
        find = f'({a}.find(a => a.startsWith("--x=")) || "")'
        for members in [
            # OST_ACCOUNTS_CMD: a value without the flag too
            [f"readonly property string p: {find}.slice(4) || backend.accountsCmdFile()", "running: p.length > 0"],
            # [""] has length 1
            [f'readonly property var p: {find}.slice(4).split(",")', "running: p.length > 0"],
            # a yes/no value has no length
            [f'readonly property var p: {a}.some(a => a.startsWith("--x"))', "running: p.length > 0"],
            # a writable property something else (its id) can set
            ["id: t", f"property string p: {find}.slice(4)", "running: p.length > 0"],
            # a regular expression with an alternative at its top
            [f"running: {a}.some(a => /^--x|--y/.test(a))"],
            # running: (x && y) || other
            [f'running: {a}.indexOf("--x") >= 0 && z || step > 0'],
        ]:
            with self.subTest(members=members):
                self.assertEqual(self.block("Timer", *members), [])

    def test_harness_timers_read_only_properties(self):
        a = "Qt.application.arguments"
        defs = {
            "sendTestText": f'({a}.find(a => a.startsWith("--send-test=")) || "").slice(12)',
            "callOut": f'{a}.indexOf("--call-out") >= 0 || callPersonOid !== ""',
            "callPersonOid": f'({a}.find(a => a.startsWith("--call-person=")) || "").slice(14)',
        }
        self.assertEqual(
            self.block("Connections", "enabled: harness.sendTestText.length > 0", defs=defs), ["--send-test"]
        )
        self.assertEqual(
            self.block("Timer", "running: harness.callOut && backend.signedIn", defs=defs),
            ["--call-out", "--call-person"],
        )
        self.assertEqual(self.block("Timer", "running: harness.sendTestLast === 0", defs=defs), [])

    def test_connections_and_loaders(self):
        a = "Qt.application.arguments"
        self.assertEqual(self.block("Connections", "target: backend", f'enabled: {a}.indexOf("--x") >= 0'), ["--x"])
        self.assertEqual(
            self.block("Connections", f'target: {a}.some(a => a.startsWith("--x=")) ? backend : null'), ["--x"]
        )
        self.assertEqual(self.block("Connections", "target: backend"), [])
        self.assertEqual(
            self.block("Loader", f'active: {a}.some(a => a.startsWith("--x=")) && backend.signedIn'), ["--x"]
        )
        self.assertEqual(self.block("Loader", f'active: {a}.indexOf("--x") >= 0', "Component.onCompleted: go()"), [])

    def test_its_own_handlers(self):
        a = "Qt.application.arguments"
        run = f'running: {a}.indexOf("--x") >= 0'
        self.assertEqual(self.block("Timer", run, "onRunningChanged: log(running)"), ["--x"])
        self.assertEqual(
            self.block("Timer", run, f'Component.onCompleted: if ({a}.indexOf("--x") >= 0) log()'), ["--x"]
        )
        self.assertEqual(
            self.block("Timer", run, f'Component.onCompleted: if ({a}.indexOf("--y") >= 0) log()'), ["--x", "--y"]
        )
        self.assertEqual(self.block("Timer", run, "Component.onCompleted: log()"), [])

    def test_predicates(self):
        a = "Qt.application.arguments"
        self.assertEqual(
            self.block("Timer", f'running: {a}.some(a => a.startsWith("--x") && !/^--x=(a|b)$/.test(a))'), ["--x"]
        )
        self.assertEqual(self.block("Timer", f"running: {a}.some(a => /^--x-(a|b)=/.test(a))"), ["--x"])
        self.assertEqual(self.block("Timer", f'running: {a}.some(a => a.indexOf("--x=") === 0)'), ["--x"])
        self.assertEqual(self.block("Timer", f'running: {a}.includes("--x")'), ["--x"])
        self.assertEqual(self.block("Timer", f'running: {a}.some(a => a.endsWith("--x"))'), [])

    def held(self, *lines):
        lines = ["    Timer {", *lines, "    }"]
        return hm.Block(lines, 0, 0, len(lines), {}).gate

    def test_objects_a_block_holds(self):
        # Codex on #753: the calendar mode's --cal-watch Connections, held by
        # its --cal-test timer, has an enabled: of its own; the file must load
        # for either flag.
        a = "Qt.application.arguments"
        run = f'        running: {a}.indexOf("--x") >= 0'
        conn = "        property var conn: Connections {"
        self.assertEqual(
            self.held(
                run,
                conn,
                "            target: backend",
                f'            enabled: {a}.some(a => a.startsWith("--y="))',
                "        }",
            ),
            ["--x", "--y"],
        )
        # enabled by something the gating can't follow: made in every run
        self.assertEqual(self.held(run, conn, '            enabled: !!t.arg("y")', "        }"), [])
        # no enabled: and an always-there target: on in every run
        self.assertEqual(
            self.held(run, conn, "            target: backend", "            function onX() { go() }", "        }"), []
        )
        # gated by the block itself, through its id
        self.assertEqual(
            self.held(
                "        id: t", run, conn, "            target: backend", "            enabled: t.running", "        }"
            ),
            ["--x"],
        )
        self.assertEqual(
            self.held("        id: t", run, conn, "            target: t.running ? backend : null", "        }"),
            ["--x"],
        )
        # inert: a Timer nothing starts, a Component, a Loader's sourceComponent, an object with no handlers
        self.assertEqual(self.held(run, "        property Timer wait: Timer { interval: 3000 }"), ["--x"])
        self.assertEqual(
            self.held(
                run,
                "        property Component c: Component {",
                "            Item { Component.onCompleted: go() }",
                "        }",
            ),
            ["--x"],
        )
        self.assertEqual(self.held(run, "        property TextEdit clip: TextEdit {}"), ["--x"])
        # an object whose own handler runs when it is made
        self.assertEqual(
            self.held(run, "        property var i: Item {", "            Component.onCompleted: go()", "        }"), []
        )

    def test_a_flag_property_with_a_value_of_its_own(self):
        # HarnessMode_accounts_cmd.qml: --accounts-cmd=<file>, or
        # OST_ACCOUNTS_CMD without the flag, so it is made in every run.
        a = "Qt.application.arguments"
        find = f'({a}.find(a => a.startsWith("--x=")) || "")'
        own = f"        readonly property string file: {find}.slice(4) || backend.accountsCmdFile()"
        self.assertEqual(self.gate("file.length > 0 && backend.testHarness()", own), [])
        plain = f"        readonly property string file: {find}.slice(4)"
        self.assertEqual(self.gate("file.length > 0", plain), ["--x"])
        tail = f'        readonly property string file: {find}.split("=")[1] || ""'
        self.assertEqual(self.gate("file.length > 0", tail), ["--x"])


class Always(unittest.TestCase):
    """What the check wants of a file made in every harness run (TASK-0889)."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.qml = self.tmp.name
        with open(os.path.join(self.qml, hm.TIMERS), "w") as f:
            f.write(TIMERS)
        split(self.qml)

    def tearDown(self):
        self.tmp.cleanup()

    def path(self, name):
        return os.path.join(self.qml, name)

    def edit(self, name, old, new):
        with open(self.path(name)) as f:
            text = f.read()
        self.assertEqual(text.count(old), 1)
        with open(self.path(name), "w") as f:
            f.write(text.replace(old, new))

    def test_an_always_file_says_why(self):
        self.assertEqual(hm.check(self.qml), [])
        self.edit("HarnessMode_odd_test.qml", "// always: the fixture's\n", "")
        problems = hm.check(self.qml)
        self.assertEqual(len(problems), 1)
        self.assertIn("HarnessMode_odd_test.qml: made in every harness run, with no '// always: <why>'", problems[0])

    def test_always_with_blocks_that_need_a_flag_is_refused_and_split_names_it(self):
        self.edit(
            "HarnessMode_edit_test.qml", "// harness-flags: --edit-test\n", "// harness-flags: always\n// always: no\n"
        )
        problems = hm.check(self.qml)  # (and HarnessModes.qml is stale with it)
        self.assertIn("says always, but its blocks run only with --edit-test", problems[0])
        hm.split(self.qml)
        with open(self.path("HarnessMode_edit_test.qml")) as f:
            text = f.read()
        self.assertIn("// harness-flags: --edit-test\n//\n", text)
        self.assertNotIn("// always:", text)
        self.assertEqual(hm.check(self.qml), [])


if __name__ == "__main__":
    unittest.main()
