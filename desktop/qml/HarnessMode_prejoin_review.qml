// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --prejoin-review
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

    // --prejoin-review=<scenario> --join-url=<meeting> (TASK-0605/0623
    // review fixes, live): cancel-placing / cancel-promoting / cancel-fresh
    // (Cancel while Connecting at each stage of Join now), speaker (the
    // pre-join's speaker off, then the next call's volume), automute (the
    // note in both layouts, its threshold lowered to 1), people (Edit
    // display name and an invite with the People pane open), camflyout (the
    // camera flyout and Don't use audio, captured), consent (the
    // meeting's checks from the preheat, Join now, the pre-meeting consent
    // dialog captured and accepted, then the join), policy (TASK-0642: the
    // meeting policy's gates in the pre-join, on the bar and in the share
    // tray). REVIEW lines, -review-*.png.
    Timer {
        id: prejoinReview
        readonly property string scenario: (Qt.application.arguments.find(a => a.startsWith("--prejoin-review=")) || "").slice(17)
        running: scenario !== "" && backend.signedIn && harness.joinUrl.length > 0
        interval: 250; repeat: true
        // (Starts 10 s in: the push channel is up by then, which the
        // preheat needs.)
        property int t: -40
        property int mark: -1
        property int mark2: -1
        property int vol0: -1
        property string room: ""
        function log(a, b, c, d, e, f) { console.warn("REVIEW", scenario, t, a, b === undefined ? "" : b, c === undefined ? "" : c, d === undefined ? "" : d, e === undefined ? "" : e, f === undefined ? "" : f) }
        function grabPj(n) { needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-review-" + n + ".png"))) }
        function grabCw(n) { needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-review-" + n + ".png"))) }
        readonly property bool preheated: !!callBackend.prejoinInfoJson
        readonly property string st: callBackend.callState
        function sections() {
            const rows = JSON.parse(needCallWindow().peoplePaneForTest().rowsForTest())
            return rows.filter(r => r.kind === "section").map(r => r.title).join(" | ")
        }
        onTriggered: {
            t++
            if (t <= 0) return
            const pj = needPreJoin()
            if (t === 1) {
                needCalendar().joinMeeting(harness.joinUrl, "OST TEST pp review")
                if (scenario === "automute") needPreJoin().autoMuteThreshold = 1
                return
            }
            if (mark < 0 && preheated && scenario !== "cancel-placing") { mark = t; log("preheated", callBackend.prejoinInfoJson.length, "canJoin", pj.canJoin) }
            switch (scenario) {
            case "cancel-placing":
                if (t === 2) { log("join now while the preheat is placed; preheated", preheated, "canJoin", pj.canJoin); pj.joinNow() }
                else if (t === 4) { log("cancel; state", st, "connecting", pj.connecting); pj.cancel() }
                else if (t === 84) { log("20 s later: state", st, "connecting", pj.connecting, "visible", pj.visible); Qt.quit() }
                break
            case "cancel-promoting":
                if (mark > 0 && t === mark + 4) { log("join now on the preheated call"); pj.joinNow() }
                else if (mark > 0 && t === mark + 5) { log("cancel; state", st, "connecting", pj.connecting); pj.cancel() }
                else if (mark > 0 && t === mark + 85) { log("20 s later: state", st, "connecting", pj.connecting, "visible", pj.visible); Qt.quit() }
                break
            case "cancel-fresh":
                if (mark > 0 && t === mark + 2) { log("withdraw the preheat"); callBackend.cancelPrejoin() }
                else if (mark > 0 && t === mark + 10) { log("join now (fresh)"); pj.joinNow() }
                else if (mark > 0 && t === mark + 16) { log("cancel; state", st, "connecting", pj.connecting); pj.cancel() }
                else if (mark > 0 && t === mark + 96) { log("20 s later: state", st, "connecting", pj.connecting, "visible", pj.visible); Qt.quit() }
                break
            case "speaker":
                if (mark > 0 && t === mark + 2 && mark2 === -1) { vol0 = callBackend.speakerVolume(); log("volume before", vol0); pj.speakerOn = false; grabPj("speaker-off"); pj.joinNow() }
                else if (mark2 === -1 && st === "connected") { mark2 = t; log("connected") }
                else if (mark2 > 0 && t === mark2 + 12) { log("first call's volume", callBackend.speakerVolume()); callBackend.hangUp() }
                else if (mark2 > 0 && t === mark2 + 24) { log("after it ended: state", st, "volume", callBackend.speakerVolume(), "was", vol0); mark = -1; mark2 = -2; needCalendar().joinMeeting(harness.joinUrl, "OST TEST pp review") }
                else if (mark2 === -2 && mark > 0 && t === mark + 2) { log("next call: speakerOn", pj.speakerOn); pj.joinNow() }
                else if (mark2 === -2 && st === "connected") { mark2 = -3 - t; log("next call connected") }
                else if (mark2 < -2 && t === -mark2 - 3 + 12) { log("next call's volume", callBackend.speakerVolume(), "was", vol0); callBackend.hangUp() }
                else if (mark2 < -2 && t === -mark2 - 3 + 24) Qt.quit()
                break
            case "automute":
                if (mark2 < 0 && pj.autoMuted) { mark2 = t; log("auto-muted; micOn", pj.micOn, "tip", JSON.stringify(pj.autoMuteTipForTest())) }
                else if (mark2 > 0 && t === mark2 + 2) grabPj("automute-wide")
                else if (mark2 > 0 && t === mark2 + 6) pj.width = 700
                else if (mark2 > 0 && t === mark2 + 8) { pj.autoMuted = false; pj.micOn = true; pj.takeDetails(); log("narrow", pj.narrow, "micOn", pj.micOn, "tip", JSON.stringify(pj.autoMuteTipForTest())) }
                else if (mark2 > 0 && t === mark2 + 10) grabPj("automute-narrow")
                else if (mark2 > 0 && t === mark2 + 12) pj.cancel()
                else if (mark2 > 0 && t === mark2 + 20) Qt.quit()
                else if (t === 160) { log("never auto-muted; info", callBackend.prejoinInfoJson.slice(0, 200)); pj.cancel(); Qt.quit() }
                break
            case "camflyout":
                // TASK-0605 #8: the camera flyout (More video settings) and
                // Don't use audio's text, captured.
                if (mark > 0 && t === mark + 2) pj.deviceFlyoutForTest("camera")
                else if (mark > 0 && t === mark + 6) grabPj("camflyout")
                else if (mark > 0 && t === mark + 8) { pj.deviceFlyoutForTest(""); pj.audio = "none" }
                else if (mark > 0 && t === mark + 10) grabPj("noaudio")
                else if (mark > 0 && t === mark + 12) pj.cancel()
                else if (mark > 0 && t === mark + 16) Qt.quit()
                break
            case "organizer": {
                // TASK-0603 #7 live, as the organizer: one person waiting in
                // the lobby (LobbyToast's More info), held two minutes for
                // Teams desktop's capture; then admitted, a breakout room
                // opened (the More menu without Lock the meeting), held three
                // minutes, closed and removed.
                const cw = needCallWindow()
                const lob = JSON.parse(callBackend.callLobbyJson || "[]")
                if (mark > 0 && t === mark + 2 && mark2 < 0) pj.joinNow()
                else if (mark2 === -1 && st === "connected") { mark2 = -2; log("connected; waiting for the lobby") }
                else if (mark2 === -2 && lob.length === 1) { mark2 = t; log("lobby one", lob[0].name) }
                else if (mark2 > 0 && t === mark2 + 8) { const lt = cw.lobbyToastForTest(); log("toast visible", lt.visible, "lobby", cw.lobby.length); grabCw("lobby-toast") }
                else if (mark2 > 0 && t === mark2 + 480) { log("admit"); callBackend.admitFromLobby(lob.length ? lob[0].id : "", lob.length ? lob[0].name : "", false) }
                else if (mark2 > 0 && t === mark2 + 520) { log("more before rooms", JSON.stringify(cw.moreItems.map(i => i.k))); cw.createBreakoutRooms(1, "manual", []) }
                else if (mark2 > 0 && t === mark2 + 580) { log("rooms", JSON.stringify(cw.breakoutRooms.map(r => r.name))); cw.breakoutRun("open", { threads: cw.breakoutRooms.map(r => r.thread) }) }
                else if (mark2 > 0 && t === mark2 + 640) { log("rooms open", JSON.stringify(cw.breakoutRooms.map(r => r.open)), "more", JSON.stringify(cw.moreItems.map(i => i.k))); grabCw("rooms-open") }
                else if (mark2 > 0 && t === mark2 + 1360) cw.breakoutRun("close", { threads: cw.breakoutRooms.map(r => r.thread) })
                else if (mark2 > 0 && t === mark2 + 1420) { log("closed; more", JSON.stringify(cw.moreItems.map(i => i.k))); cw.breakoutRun("delete_all", {}) }
                else if (mark2 > 0 && t === mark2 + 1460) callBackend.hangUp()
                else if (mark2 > 0 && t === mark2 + 1480) Qt.quit()
                else if (mark2 === -2 && t === 2400) { log("nobody came to the lobby"); callBackend.hangUp() }
                else if (mark2 === -2 && t === 2420) Qt.quit()
                break
            }
            case "spotlights": {
                // TASK-0603 #7 live, as the organizer: you and the other
                // person spotlighted, held 150 s for Teams desktop's capture
                // of its Stop all spotlights; then OST's own More action,
                // its confirmation captured and confirmed.
                const cw = needCallWindow()
                const lob = JSON.parse(callBackend.callLobbyJson || "[]")
                const other = cw.people.find(p => !p.you && !p.calling && !p.failed)
                if (mark > 0 && t === mark + 2 && mark2 < 0) pj.joinNow()
                else if (mark2 === -1 && st === "connected") { mark2 = -2; log("connected; waiting for someone") }
                else if (mark2 === -2 && lob.length) { log("admit", lob[0].name); callBackend.admitFromLobby(lob[0].id, lob[0].name, false); mark2 = -3 }
                else if ((mark2 === -2 || mark2 === -3) && other) { mark2 = t; log("other here", other.name) }
                else if (mark2 > 0 && t === mark2 + 8) { log("spotlight me"); cw.participantAction("spotlight", cw.selfId, "", "") }
                else if (mark2 > 0 && t === mark2 + 20) { const o = cw.people.find(p => !p.you); log("spotlight", o ? o.name : "nobody"); if (o) cw.participantAction("spotlight", o.id, o.name || "", "") }
                else if (mark2 > 0 && t === mark2 + 60) { log("spotlighted", cw.spotlighted.length, "more", JSON.stringify(cw.moreItems.map(i => i.k))); grabCw("spotlights") }
                else if (mark2 > 0 && t === mark2 + 660) { log("before stop: spotlighted", cw.spotlighted.length); cw.runMoreAction("stopSpotlights") }
                else if (mark2 > 0 && t === mark2 + 668) { log("confirm", cw.spotlightAskForTest()); grabCw("stopall-confirm") }
                else if (mark2 > 0 && t === mark2 + 672) cw.spotlightConfirmForTest()
                else if (mark2 > 0 && t === mark2 + 700) { log("after stop: spotlighted", cw.spotlighted.length); callBackend.hangUp() }
                else if (mark2 > 0 && t === mark2 + 720) Qt.quit()
                else if (mark2 < 0 && t === 2400) { log("nobody came"); callBackend.hangUp() }
                else if (mark2 < 0 && t === 2420) Qt.quit()
                break
            }
            case "consent": {
                const cd = pj.consentDialogForTest()
                if (mark > 0 && t === mark + 2 && mark2 < 0) { log("checks", JSON.stringify(JSON.parse(callBackend.prejoinInfoJson).checks || null)); pj.joinNow() }
                else if (mark > 0 && t === mark + 10 && mark2 < 0) { log("consent dialog", cd.visible, cd.title, cd.status, cd.content.length); grabPj("consent") }
                else if (mark > 0 && t === mark + 12 && mark2 < 0) { if (cd.visible) cd.accept() }
                else if (mark2 < 0 && st === "connected") { mark2 = t; log("connected") }
                else if (mark2 > 0 && t === mark2 + 8) callBackend.hangUp()
                else if (mark2 > 0 && t === mark2 + 16) Qt.quit()
                else if (mark2 < 0 && t === 240) { log("never connected; state", st, "end", callBackend.callEndReason || ""); grabPj("consent-end"); pj.cancel() }
                else if (mark2 < 0 && t === 248) Qt.quit()
                break
            }
            case "people": {
                const cw = needCallWindow()
                if (mark > 0 && t === mark + 2 && mark2 < 0) pj.joinNow()
                else if (mark2 < 0 && st === "connected") { mark2 = t; log("connected") }
                else if (mark2 > 0 && t === mark2 + 8) cw.side = "people"
                else if (mark2 > 0 && t === mark2 + 24) {
                    log("sections", sections(), "renaming", callBackend.callParticipantRenaming)
                    const r = JSON.parse(cw.peoplePaneForTest().rowsForTest()).find(x => x.kind === "person" && x.p && x.p.name === "OST Test Room")
                    room = r ? r.p.id : ""
                    grabCw("people")
                }
                else if (mark2 > 0 && t === mark2 + 26) { log("rename to OST Test 2 (Lab)"); callBackend.participantAction("rename", cw.selfId, "OST Test 2 (Lab)", "") }
                else if (mark2 > 0 && t === mark2 + 46) { log("own row", cw.people[0].name, "status", backend.statusText || ""); grabCw("rename") }
                else if (mark2 > 0 && t === mark2 + 48) { log("invite", room); if (room) cw.invitePerson(room, "OST Test Room") }
                else if (mark2 > 0 && t === mark2 + 62) {
                    const r = JSON.parse(cw.peoplePaneForTest().rowsForTest()).find(x => x.kind === "person" && x.p && x.p.id === room)
                    log("after the invite", sections(), "room row", r ? JSON.stringify({ calling: r.p.calling, failed: r.p.failed }) : "none")
                    grabCw("invite")
                }
                else if (mark2 > 0 && t === mark2 + 64) { if (room) callBackend.participantAction("cancelInvite", room, "OST Test Room", "") }
                else if (mark2 > 0 && t === mark2 + 70) { log("after cancel", sections()); callBackend.participantAction("rename", cw.selfId, "", ""); }
                else if (mark2 > 0 && t === mark2 + 78) callBackend.hangUp()
                else if (mark2 > 0 && t === mark2 + 86) Qt.quit()
                break
            }
            case "policy": {
                const cw = needCallWindow()
                if (mark > 0 && t === mark + 8 && mark2 < 0) { log("prejoin camera", pj.cameraOn, "policy", JSON.stringify(cw.callingPolicy)); grabPj("policy-prejoin") }
                else if (mark > 0 && t === mark + 10 && mark2 < 0) pj.joinNow()
                else if (mark2 < 0 && st === "connected") { mark2 = t; log("connected") }
                else if (mark2 > 0 && t === mark2 + 16) {
                    log("policy", JSON.stringify(cw.callingPolicy), "reactionsOff", callBackend.callReactionsOff, "facts.reactions", cw.ubarFacts.reactions)
                    log("bar", JSON.stringify(cw.ubar.bar), "more", JSON.stringify(cw.ubar.more), "disabled", JSON.stringify(cw.ubar.disabled))
                    grabCw("policy-call")
                }
                else if (mark2 > 0 && t === mark2 + 18) cw.openShareTray()
                else if (mark2 > 0 && t === mark2 + 26) {
                    const tray = cw.shareTrayForTest()
                    log("tray mode", tray.screenSharingMode, "screensOff", tray.screensOff, "windowsOff", tray.windowsOff, "tip", tray.screensOffTip)
                    grabCw("policy-share")
                }
                else if (mark2 > 0 && t === mark2 + 28) cw.shareTrayForTest().close()
                else if (mark2 > 0 && t === mark2 + 30) callBackend.hangUp()
                else if (mark2 > 0 && t === mark2 + 38) Qt.quit()
                else if (mark2 < 0 && t === 400) { log("never connected; state", st); Qt.quit() }
                break
            }
            }
        }
    }
    ]
}
