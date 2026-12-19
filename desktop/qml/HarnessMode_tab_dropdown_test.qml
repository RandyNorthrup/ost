// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tab-dropdown-test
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

    // --tab-dropdown-test with --open-chat=<id> --size=<narrow> --shots=<dir>:
    // under 640 the tabs fold into Teams' dropdown under the title; logs
    // TABDROPDOWN (the header width, the button, the menu's rows) and
    // captures the header and the open menu.
    Timer {
        running: Qt.application.arguments.indexOf("--tab-dropdown-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp/act").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "tabdropdown-" + n + ".png"))
            const r2 = v => Math.round(v * 100) / 100
            if (st === 3) { console.warn("TABDROPDOWN header", r2(conversation.width), "narrow", conversation.narrowTitle, "shown", conversation.tabDropdownShownForTest(), "tabs", JSON.stringify(conversation.tabNames)); shot("header") }
            else if (st === 4) {
                const m = conversation.tabDropdownForTest()
                const rows = []
                const walk = it => { for (var i = 0; i < it.children.length; i++) { var c = it.children[i]; if (!c.visible) continue; if (c.modelData !== undefined && c.modelData && (c.modelData.label || c.modelData.separator)) { var q = c.mapToItem(m.contentItem, 0, 0); rows.push([c.modelData.separator ? "|" : c.modelData.label, r2(q.y), c.modelData.checked ? "checked" : "", c.modelData.split ? "split" : "", c.modelData.enabled === false ? "disabled" : ""]) } else walk(c) } }
                walk(m.contentItem)
                Qt.callLater(() => { var p = m.contentItem.mapToItem(null, 0, 0); console.warn("TABDROPDOWN menu", r2(p.x), r2(p.y), r2(m.width), r2(m.height), JSON.stringify(rows)) })
            }
            else if (st === 5) shot("menu")
            else if (st === 6) Qt.quit()
        }
    }
    ]
}
