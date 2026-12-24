# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""Tests for tools/lint/asi_paren.py (TASK-1106)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(__file__))
import asi_paren  # noqa: E402

# SearchView.qml as #929 first had it (Codex's P2): the cast's line joined
# the assignment before it, so the prompt was never sent.
SEARCH_VIEW_929 = """    function sendCopilotPrompt() {
        if (!copilotLaunch || !copilotHost.item || copilotSent) return
        copilotSent = true
        (copilotHost.item as WebApp).sendFrameMessage("updatePromptInputData", [copilotLaunch.prompt])
    }
"""

# The same as merged: the cast in a local first.
SEARCH_VIEW_FIXED = """    function sendCopilotPrompt() {
        const app = copilotHost.item as WebApp
        if (!copilotLaunch || !app || copilotSent) return
        copilotSent = true
        app.sendFrameMessage("updatePromptInputData", [copilotLaunch.prompt])
    }
"""


class AsiParen(unittest.TestCase):
    def test_the_929_line_is_found(self):
        found = asi_paren.hazards(SEARCH_VIEW_929)
        self.assertEqual([n for n, _, _ in found], [4])
        self.assertEqual(found[0][1], "copilotSent = true")

    def test_the_fix_is_clean(self):
        self.assertEqual(asi_paren.hazards(SEARCH_VIEW_FIXED), [])

    def test_brackets_and_backticks_too(self):
        self.assertEqual(len(asi_paren.hazards("const a = b\n[1, 2].forEach(f)\n")), 1)
        self.assertEqual(len(asi_paren.hazards("const a = b\n`x`.length\n")), 1)

    def test_lines_that_go_on_are_not_hazards(self):
        for prev in ("const a = b;", "f(", "x = [", "a ? b :", "const s = a +", "items.map(x =>",
                     "if (on)", "} else if (x)", "for (const k of keys)", "while (i < n)", "return",
                     "} else", "foo({", "x = y ||"):
            self.assertEqual(asi_paren.hazards(prev + "\n(z).f()\n"), [], prev)

    def test_a_block_end_and_comments(self):
        # A "}" ends a statement; comments between don't count as the line before.
        self.assertEqual(asi_paren.hazards("}\n(x).f()\n"), [])
        self.assertEqual(len(asi_paren.hazards("a = b\n// a note\n(x).f()\n")), 1)
        self.assertEqual(asi_paren.hazards("a = b;\n/* a\n note */\n(x).f()\n"), [])
        self.assertEqual(asi_paren.hazards("a = b // why\n// more\n"), [])


if __name__ == "__main__":
    unittest.main()
