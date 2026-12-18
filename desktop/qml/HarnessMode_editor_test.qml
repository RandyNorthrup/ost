// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --editor-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --editor-test: Teams' Editor in the compose box of the test group chat
    // (never sent): misspellings squiggled, the card on the first, its first
    // suggestion applied, Ignore all on another; the box is cleared. Logs
    // EDITOR lines.
    Timer {
        running: Qt.application.arguments.indexOf("--editor-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2000; repeat: true
        property int step: 0
        property string before: ""
        onTriggered: {
            const log = (...a) => console.warn("EDITOR", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const c = conversation.composeForTest()
            const words = () => c.critiques.map(x => x.word + "@" + x.start + "→" + x.suggestions.slice(0, 3).join("/"))
            switch (step) {
            case 0: { const g = harness.testGroupChat(); if (!g) { harness.stopNoTestChat(); return } chatBackend.selectChat(g.id, g.name); break }
            case 2: c.setPlain("Thsi is a tset of teh speling"); break
            case 6: log("critiques", words()); cap("squiggles"); break
            case 7: c.critiqueCardForTest(0); break
            case 8: cap("card"); break
            case 9: { const cr = c.critiques[0]; c.closeCardForTest(); c.applySuggestion(cr, cr.suggestions[0]); break }
            case 12: log("fixed", c.plainText(), words()); cap("fixed"); break
            case 13: { const t = c.critiques.find(x => x.word === "teh"); if (t) chatBackend.editorIgnoreWord(t.word); break }
            case 14: log("ignored teh", words()); break
            case 15: c.setPlain(""); break
            case 16: log("cleared", JSON.stringify(c.plainText())); before = settingsBackend.setting("editorCritiques"); showEditorSettings(true); break
            case 18: cap("manage-empty"); settingsBackend.editorSetLanguages('["en-us"]'); break
            case 21: log("settings", JSON.parse(settingsBackend.editorSettingsJson()).languages); cap("manage"); break
            case 22: showEditorSettings(false); break
            case 25: log("options", settingsBackend.editorCategoriesJson("en-us").slice(0, 200)); cap("options"); break
            case 26: settingsBackend.setSetting("editorCritiques", JSON.stringify({ "en-us": { "d1cf9ade-e82a-45aa-98b8-9ee16a0dc132": "0", "19a112ec-21fd-432a-9d1f-195e5e94a00b": "1" } })); break
            case 27: cap("options-changed"); break
            case 28: settingsBackend.setSetting("editorCritiques", before); settingsBackend.editorSetLanguages("[]"); break
            case 31: log("restored", JSON.parse(settingsBackend.editorSettingsJson()).languages, settingsBackend.setting("editorCritiques")); Qt.quit(); return
            }
            step++
        }
    }
    ]
}
