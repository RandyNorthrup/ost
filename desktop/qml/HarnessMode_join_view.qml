// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --join-pages --join-view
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

    // --join-test: join the "OST calendar test" meeting from the calendar,
    // stay 20 s (--join-stay=<s> more), capture the call window, leave.
    // --join-view: walk Teams' View menu options in a joined meeting,
    // capturing the stage after each (with --join-test --join-stay=…).
    Timer {
        running: (Qt.application.arguments.indexOf("--join-view") >= 0 || Qt.application.arguments.indexOf("--join-pages") >= 0)
            && callBackend.callState === "connected" && callBackend.callRosterJson.length > 4
        interval: 3000; repeat: true
        property int step: 0
        // --join-pages: the gallery's pages (gallery size 4, then page 2).
        readonly property var plan: Qt.application.arguments.indexOf("--join-pages") >= 0 ? [
            ["pages-16", () => {}],
            ["pages-4", () => { needCallWindow().storedGallerySize = 4 }],
            ["pages-4-next", () => { needCallWindow().galleryPage = 1 }],
            ["pages-4-back", () => { needCallWindow().galleryPage = 0 }]
        ] : [
            ["gallery", () => {}],
            ["menu", () => needCallWindow().viewMenuForTest(-1)],
            ["menu-size", () => needCallWindow().viewMenuForTest(4)],
            ["menu-more", () => needCallWindow().viewMenuForTest(6)],
            ["speaker-side", () => { needCallWindow().closeMenusForTest(); needCallWindow().layout = "speaker" }],
            ["speaker-top", () => { needCallWindow().galleryAtTop = true }],
            ["speaker-menu", () => needCallWindow().viewMenuForTest(4)],
            ["gallery-me-out", () => { needCallWindow().closeMenusForTest(); needCallWindow().galleryAtTop = false; needCallWindow().layout = "gallery"; needCallWindow().meInGallery = false }],
            ["gallery-hide-me", () => { needCallWindow().meInGallery = true; needCallWindow().hideMe = true }],
            ["videos-off", () => { needCallWindow().hideMe = false; needCallWindow().incomingVideoOff = true }],
            ["videos-on", () => { needCallWindow().incomingVideoOff = false }],
            ["room", () => { needCallWindow().roomMode = true }],
            ["room-off", () => { needCallWindow().roomMode = false }],
            ["presenting", () => {}],
            ["popout", () => { needCallWindow().contentPoppedOut = needCallWindow().presenting }],
            ["popin", () => { needCallWindow().contentPoppedOut = false }],
            ["focus", () => { needCallWindow().layout = needCallWindow().presenting ? "focus" : needCallWindow().layout }],
            ["unfocus", () => { needCallWindow().layout = "gallery" }]
        ]
        // Even ticks act, odd ticks capture what that action left.
        onTriggered: {
            const i = Math.floor(step / 2)
            if (i >= plan.length) { stop(); callBackend.hangUp(); quitLater.start(); return }
            if (step % 2 === 0) {
                plan[i][1]()
            } else {
                const name = plan[i][0]
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-view-" + name + ".png")))
                if (name === "room" && needCallWindow().roomWindow)
                    needCallWindow().roomWindow.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-view-room-window.png")))
                console.warn("VIEW", name, "layout", needCallWindow().layout, "share", callBackend.callShareMri, "videos", callBackend.callVideoJson)
            }
            step++
        }
    }
    ]
}
