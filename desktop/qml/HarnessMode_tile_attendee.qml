// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tile-menu-test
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

    Timer {
        running: Qt.application.arguments.indexOf("--tile-menu-test") >= 0 && !harness.tileTestDone && callBackend.callState === "connected"
        interval: 2000; repeat: true
        property int k: 0
        property int at: -1
        onTriggered: {
            const others = needCallWindow().others || []
            // (With only a room in, the room stands in for someone else.)
            const other = others.find(p => !p.room && p.active !== false) || (k > 20 ? others.find(p => !!p.room) : null)
            const room = others.find(p => !!p.room)
            const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-tile-" + n + ".png")))
            const log = (what, extra) => console.warn("TILE", what, JSON.stringify(extra === undefined ? needCallWindow().tileMenuItemsForTest() : extra))
            k++
            if (at < 0) {
                if (k === 1 || k % 5 === 0) console.warn("TILE waiting", JSON.stringify(others.map(p => [p.name, p.id, p.role, !!p.room, !!p.guest])), "me", needCallWindow().myRole, "invite", needCallWindow().inviteUrl)
                // --tile-attendee: once the organizer has made us an attendee.
                if (Qt.application.arguments.indexOf("--tile-attendee") >= 0 && needCallWindow().myRole !== "attendee" && k < 60) return
                if (other && needCallWindow().videoKeys[other.id]) at = k
                else if (other && k > 40) at = k
                else if (k > 150) { console.warn("TILE nobody else"); harness.tileTestDone = true }
                return
            }
            const s = k - at
            const attendee = Qt.application.arguments.indexOf("--tile-attendee") >= 0
            if (s === 1) { needCallWindow().side = ""; needCallWindow().tileHoverForTest = other.id; log("people", others.map(p => [p.name, p.role, !!p.room, !!p.guest, !!needCallWindow().videoKeys[p.id], !!p.muted])) }
            else if (s === 2) grab("hover")
            else if (s === 3) needCallWindow().requestTileMenuForTest(other.id)
            else if (s === 4) { log("menu other " + other.name); grab("menu-other") }
            else if (s === 5) { needCallWindow().tileMenuCloseForTest(); needCallWindow().tileHoverForTest = room ? room.id : ""; if (room) needCallWindow().requestTileMenuForTest(room.id) }
            else if (s === 6) { if (room) { log("menu room " + room.name); grab("menu-room") } }
            else if (s === 7) { needCallWindow().tileMenuCloseForTest(); needCallWindow().tileHoverForTest = "me"; needCallWindow().requestTileMenuForTest("me") }
            else if (s === 8) { log("menu me"); grab("menu-me") }
            else if (s === 9) { needCallWindow().tileMenuCloseForTest(); needCallWindow().tileHoverForTest = ""; needCallWindow().openTileMenuAt(needCallWindow().contentItem, needCallWindow().contentItem.width * 0.75, 300, other) }
            else if (s === 10) { log("context menu"); grab("menu-context") }
            else if (s === 11) { needCallWindow().tileMenuCloseForTest(); needCallWindow().tileMenuChooseForTest(other.id, "fit") }
            else if (s === 12) { log("fitted", needCallWindow().fittedIds); grab("fit"); needCallWindow().requestTileMenuForTest(other.id) }
            else if (s === 13) { log("menu after fit"); needCallWindow().tileMenuCloseForTest(); needCallWindow().tileMenuChooseForTest(other.id, "fill") }
            else if (s === 14) log("filled", needCallWindow().fittedIds)
            else if (s === 15) { needCallWindow().tileMenuChooseForTest(other.id, "pin") }
            else if (s === 16) { log("pinned", needCallWindow().pinnedIds); grab("pinned"); needCallWindow().requestTileMenuForTest(other.id) }
            else if (s === 17) { log("menu pinned"); needCallWindow().tileMenuCloseForTest(); needCallWindow().tileMenuChooseForTest(other.id, "unpin") }
            else if (s === 18) { log("unpinned", needCallWindow().pinnedIds); needCallWindow().tileMenuChooseForTest("me", "pin") }
            else if (s === 19) { log("me pinned", needCallWindow().pinnedIds); grab("me-pinned"); needCallWindow().requestTileMenuForTest("me") }
            else if (s === 20) { log("menu me pinned"); grab("menu-me-pinned"); needCallWindow().tileMenuCloseForTest(); needCallWindow().tileMenuChooseForTest("me", "unpin") }
            else if (s === 21) { log("me unpinned", needCallWindow().pinnedIds); needCallWindow().tileMenuChooseForTest("me", "hideMe") }
            else if (s === 22) { log("hidden me", needCallWindow().hideMe); grab("hide-me"); needCallWindow().hideMe = false }
            else if (s === 23 && !attendee) needCallWindow().tileMenuChooseForTest(other.id, "spotlight")
            else if (s === 24 && !attendee) { log("spotlight ask", needCallWindow().spotlightAskForTest()); grab("spotlight-ask"); needCallWindow().spotlightConfirmForTest() }
            else if (s === 27 && !attendee) { log("spotlighted", needCallWindow().spotlighted.map(p => p.name)); grab("spotlighted"); needCallWindow().requestTileMenuForTest(other.id) }
            else if (s === 28 && !attendee) { log("menu spotlighted"); grab("menu-spotlighted"); needCallWindow().tileMenuCloseForTest(); const p = needCallWindow().others.find(o => o.id === other.id); needCallWindow().tileMenuChooseForTest(other.id, "unspotlight") }
            else if (s === 29 && !attendee) { log("unspotlight ask", needCallWindow().spotlightAskForTest()); grab("unspotlight-ask"); needCallWindow().spotlightConfirmForTest() }
            else if (s === 32 && !attendee) log("spotlight stopped", needCallWindow().spotlighted.map(p => p.name))
            else if (s === 33 && Qt.application.arguments.indexOf("--tile-lower-hand") >= 0) {
                const h = needCallWindow().others.find(p => !!p.hand)
                log("hands", needCallWindow().others.filter(p => !!p.hand).map(p => p.name))
                if (h) { needCallWindow().requestTileMenuForTest(h.id) }
            }
            else if (s === 34 && Qt.application.arguments.indexOf("--tile-lower-hand") >= 0) {
                const h = needCallWindow().others.find(p => !!p.hand)
                log("menu raised hand"); grab("menu-hand"); needCallWindow().tileMenuCloseForTest()
                if (h) needCallWindow().tileMenuChooseForTest(h.id, "lowerHand")
            }
            else if (s === 37) { log("hands after", needCallWindow().others.filter(p => !!p.hand).map(p => p.name)); console.warn("TILE done"); harness.tileTestDone = true }
        }
    }
    ]
}
