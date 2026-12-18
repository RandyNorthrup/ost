// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --shell-keys-test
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

    // --shell-keys-test with --shots=<dir>: Teams' shell keys in the main
    // window as their handlers run them: Ctrl+F6 five times round the
    // sections and Ctrl+Shift+F6 back, Ctrl+L, Ctrl+M, Ctrl+Alt+Enter (the
    // divider; an arrow resizes) and Ctrl+Shift+Enter (back to the
    // default width), Ctrl+\\ (app bar collapsed and back), Alt+/ (the
    // shortcuts dialog). SHELLKEYS lines; shellkeys-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--shell-keys-test") >= 0 && backend.signedIn && chatList.chats.length > 0
        interval: 1500; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const dir = ((Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp/shell").slice(8)) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "shellkeys-" + n + ".png"))
            const log = (...a) => console.warn("SHELLKEYS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const where = () => {
                var f = window.activeFocusItem
                if (!f) return "none"
                var roots = window.sectionRoots()
                var names = ["search", "appbar", "list", "header", "compose"]
                var sec = "-"
                for (var i = roots.length - 1; i >= 0; i--) if (roots[i] && window.within(f, roots[i])) { sec = names[i] || ("section" + i); break }
                return sec + ":" + (f.Accessible.name || f.objectName || String(f).split("(")[0])
            }
            if (st === 0) { rail.current = "chat"; const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name); log("start", c.name, where()) }
            else if (st >= 1 && st <= 5) { const t = window.cycleSection(1); log("ctrl+f6", st, where(), "target", t ? String(t).split("(")[0] : "none", "took", !!t && t.activeFocus, "roots", window.sectionRoots().map(r => r ? String(r).split("(")[0] + (r.visible ? "" : "(hidden)") : "null")) }
            else if (st >= 6 && st <= 7) { const t = window.cycleSection(-1); log("ctrl+shift+f6", st - 5, where(), "target", t ? String(t).split("(")[0] : "none", "took", !!t && t.activeFocus) }
            else if (st === 8) { const v = window.appView(rail.current); v.forceActiveFocus(Qt.ShortcutFocusReason); log("ctrl+l", where()) }
            else if (st === 9) { conversation.focusMessages(); log("ctrl+m", where()) }
            else if (st === 10) { chatList.focusDivider(); log("ctrl+alt+enter", where(), "width", chatList.width) }
            else if (st === 11) { chatList.resetWidth(); log("ctrl+shift+enter", "width", chatList.width) }
            else if (st === 12) { rail.collapsed = !rail.collapsed; log("ctrl+backslash", "collapsed", rail.collapsed); shot("collapsed") }
            else if (st === 13) { rail.collapsed = !rail.collapsed; log("ctrl+backslash", "collapsed", rail.collapsed) }
            else if (st === 14) { needShortcutsDialog().open(); log("alt+/", "dialog", !!window.shortcutsDialog && window.shortcutsDialog.visible); shot("shortcuts") }
            else { if (window.shortcutsDialog) window.shortcutsDialog.close(); log("done"); Qt.quit() }
        }
    }
    ]
}
