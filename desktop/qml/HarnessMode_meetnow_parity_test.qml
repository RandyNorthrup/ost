// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --meetnow-parity-test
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

    // --meetnow-parity-test (TASK-0356): Calendar's Meet now twice, alone,
    // with the new meeting controls. Each round: the Meet now pre-join
    // (Phone audio offered from the meeting's dial-in), joined with the mic
    // and camera off; the stage text and the landing invite dialog; Chat
    // opened (round 1) to show that round 2 opens without it and shows its
    // own chat; More's grid. Captures meetnow-<round>-<tag>.png; lines
    // MEETNOWPARITY. The setting is restored at the end.
    Timer {
        running: Qt.application.arguments.indexOf("--meetnow-parity-test") >= 0 && backend.signedIn
        interval: 4000; repeat: true
        property int step: 0
        property int round: 1
        property string controlsBefore: ""
        // --meetnow-tab-wait: in round 1, wait for someone to join (up to
        // 10 min), then open a private chat tab with them, send a test
        // line there and capture the tab and its options.
        readonly property bool tabWait: Qt.application.arguments.indexOf("--meetnow-tab-wait") >= 0
        property int waited: 0
        onTriggered: {
            const log = (...a) => console.warn("MEETNOWPARITY", round, ...a)
            const shot = (w, tag) => w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-meetnow-" + round + "-" + tag + ".png")))
            if (tabWait && round === 1 && step === 16 && waited >= 0) {
                if (waited === 0) log("invite url", callBackend.callInviteUrl)
                if (needCallWindow().others.length === 0 && waited < 150) { waited++; return }
                const p = needCallWindow().others[0]
                log("someone joined", p ? p.name : "nobody")
                waited = -1
                if (p) needCallWindow().startPrivateChat([{ id: p.id, name: p.name }])
                step = 100
                return
            }
            if (step === 103) { log("private tabs", JSON.stringify(needCallWindow().privateTabs.map(t => t.title)), "tab", needCallWindow().chatTab, "messages", needCallWindow().privatePaneForTest.messages.length, "tabsAllowed", needCallWindow().chatTabsAllowed); shot(needCallWindow(), "private-tab") }
            else if (step === 104 && needCallWindow().privateTab) chatBackend.sendChatWindowMessage(needCallWindow().privateTab.threadId, "OST TEST 356 private tab", "[]", "")
            else if (step === 107) { log("after send", needCallWindow().privatePaneForTest.messages.length); shot(needCallWindow(), "private-sent"); needCallWindow().privatePaneForTest.paneActionForTest("options") }
            else if (step === 108) shot(needCallWindow(), "private-options")
            else if (step === 109) { needCallWindow().privatePaneForTest.paneActionForTest("options"); needCallWindow().chatTab = "everyone"; step = 16; return }
            if (step >= 100) { step++; return }
            if (step === 0) {
                controlsBefore = settingsBackend.setting("newMeetingControls")
                settingsBackend.setSetting("newMeetingControls", "true"); needCallWindow().newControls = true
                calendarBackend.calendarAction("meetNow", JSON.stringify({ subject: "OST TEST 356 meet now " + round, start: true }))
            }
            else if (step === 3) log("prejoin", needPreJoin().visible, "meetNow", needPreJoin().meetNow, "url", needPreJoin().joinUrl !== "", "phone", JSON.stringify(needPreJoin().phoneState))
            else if (step === 4) { shot(needPreJoin(), "prejoin"); needPreJoin().audio = "phone"; }
            else if (step === 5) { shot(needPreJoin(), "prejoin-phone"); needPreJoin().audio = "computer"; needPreJoin().micOn = false; needPreJoin().cameraOn = false }
            else if (step === 6) needPreJoin().joinNow()
            else if (step === 10) log("joined", callBackend.callState, "adhoc", needCallWindow().adhoc, "meetNow", needCallWindow().meetNow, "organizer", needCallWindow().organizer, "side", JSON.stringify(needCallWindow().side), "invite", needCallWindow().inviteDialogForTest().visible, "thread", callBackend.callThreadId.slice(0, 30))
            else if (step === 11) shot(needCallWindow(), "landing")
            else if (step === 12) { needCallWindow().inviteDialogForTest().close(); needCallWindow().runControl("ChatButton") }
            else if (step === 15) { log("chat", needCallWindow().side, "shows meeting chat", chatBackend.currentChatId === callBackend.callThreadId, "title", needCallWindow().chatPane.paneTitle, "actions", JSON.stringify(needCallWindow().chatPane.paneActions.map(a => a.key)), "tabsAllowed", needCallWindow().chatTabsAllowed); shot(needCallWindow(), "chat") }
            else if (step === 16) { needCallWindow().chatPane.paneActionForTest("options"); Qt.callLater(() => shot(needCallWindow(), "chat-options")) }
            else if (step === 17) { const o = needCallWindow().chatOptionsForTest(); log("options", o.visible, o.opened, o.width, o.height, o.x, o.y, o.parent); shot(needCallWindow(), "chat-options2"); needCallWindow().chatPane.paneActionForTest("options"); needCallWindow().chatPane.paneActionForTest("tab"); Qt.callLater(() => shot(needCallWindow(), "chat-picker")) }
            else if (step === 18) { needCallWindow().chatPane.paneActionForTest("tab"); needCallWindow().newMoreForTest() }
            else if (step === 19) { log("grid", JSON.stringify(needCallWindow().newGridItems.map(e => e.label))); shot(needCallWindow(), "more") }
            // Pin Facilitator and Interpreter to the bar, then reset.
            else if (step === 20) { needCallWindow().newMoreForTest().close(); needCallWindow().arrange("pin", "FacilitatorButton"); needCallWindow().arrange("pin", "AiInterpretationButtonForAll") }
            else if (step === 21) { log("pinned bar", JSON.stringify(needCallWindow().ubar.bar), "rendered", !!needCallWindow().barItem("FacilitatorButton") && needCallWindow().barItem("FacilitatorButton") !== needCallWindow().barItem("MoreButton"), !!needCallWindow().barItem("AiInterpretationButtonForAll") && needCallWindow().barItem("AiInterpretationButtonForAll") !== needCallWindow().barItem("MoreButton")); shot(needCallWindow(), "pinned"); needCallWindow().openFacilitatorMenu(null) }
            else if (step === 22) { shot(needCallWindow(), "pinned-menu") }
            else if (step === 23) { needCallWindow().openFacilitatorMenu(null); needCallWindow().arrange("reset", ""); callBackend.hangUp() }
            else if (step === 27) {
                log("left", callBackend.callState, "side", JSON.stringify(needCallWindow().side))
                if (round === 1) { round = 2; step = -1 }
            }
            else if (step === 28) {
                settingsBackend.setSetting("newMeetingControls", controlsBefore || "false")
                Qt.quit()
            }
            step++
        }
    },

    Connections {
        target: calendarBackend
        enabled: Qt.application.arguments.indexOf("--meetnow-parity-test") >= 0
        function onCalendarActionDone(op, result, error) {
            if (op !== "meetNow") return
            let r = {}
            try { r = JSON.parse(result) } catch (e) {}
            console.warn("MEETNOWPARITY made", !!r.joinUrl, error)
            if (r.joinUrl && !(!!preJoin && preJoin.visible)) needPreJoin().openMeetNowLink(r.joinUrl, r.subject || "Meeting")
        }
    }
    ]
}
