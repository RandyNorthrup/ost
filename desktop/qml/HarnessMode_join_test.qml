// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --join-test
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
        running: Qt.application.arguments.indexOf("--join-test") >= 0 && backend.signedIn
                 && (harness.joinUrl.length > 0 || calendarBackend.calendarJson.indexOf(harness.joinSubject) >= 0)
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            if (step >= 1 && step <= 5 && Qt.application.arguments.indexOf("--lobby-screen") >= 0) {
                // --lobby-screen: the pre-join screen as Teams shows it in
                // the lobby (both texts), captured, then cancelled.
                const grab = n => needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png")))
                if (step === 1) needPreJoin().lobby = true
                else if (step === 2) grab("lobby")
                else if (step === 3) needPreJoin().presenterConnected = false
                else if (step === 4) grab("lobby-nostart")
                else Qt.quit()
            } else if (step === 0) {
                const ev = harness.joinUrl.length > 0
                    ? { join_url: harness.joinUrl, subject: "OST calendar test: created from OST" }
                    : JSON.parse(calendarBackend.calendarJson).find(e => e.subject.indexOf(harness.joinSubject) === 0 && e.join_url)
                console.warn("JOIN event found", !!ev)
                // A short link (teams.microsoft.com/meet/<ID>?p=<passcode>):
                // Join with an ID, as Teams resolves it.
                const shortLink = /\/meet\/(\d+)\?p=([^&]+)/.exec(ev.join_url)
                if (shortLink) needCalendar().joinWithId(shortLink[1], decodeURIComponent(shortLink[2]))
                else needCalendar().joinMeeting(ev.join_url, ev.subject)
                // --join-prejoin-camera: turn the camera on in pre-join.
                if (Qt.application.arguments.indexOf("--join-prejoin-camera") >= 0) needPreJoin().cameraOn = true
            } else if (step === 1) {
                if (Qt.application.arguments.indexOf("--join-noaudio") >= 0) needPreJoin().audio = "room"
                needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-prejoin.png")))
                // --prejoin-narrow (TASK-0625): the same pre-join 700 wide.
                if (Qt.application.arguments.indexOf("--prejoin-narrow") >= 0) narrowShot.start()
            } else if (step === 2 && narrowShot.running) {
                return
            } else if (step === 2) {
                // --join-noaudio: pick Room audio (capture), then Don't use audio.
                if (Qt.application.arguments.indexOf("--join-noaudio") >= 0) needPreJoin().audio = "none"
                // --join-muted: switch the mic off in pre-join.
                const noAudio = needPreJoin().audio === "none"
                const cam = needPreJoin().cameraOn
                // --join-preview-attendee (a town hall we present in, TASK-0217):
                // the split Join now's Preview as Attendee.
                if (Qt.application.arguments.indexOf("--join-preview-attendee") >= 0) {
                    // Wait (up to 40 s) for the preheat to tell the event and
                    // our role, then capture the split Join now's menu.
                    harness.previewWait = (harness.previewWait || 0) + 1
                    if (!callBackend.prejoinEventJson && harness.previewWait < 20) { console.warn("JOIN preview waiting for the event"); return }
                    if (harness.previewWait < 100) {
                        console.warn("JOIN preview prejoin event", callBackend.prejoinEventJson)
                        needPreJoin().joinMenuOpenForTest()
                        harness.previewWait = 100; return
                    }
                    if (harness.previewWait === 101) { needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-prejoin-menu.png"))); return }
                    needPreJoin().close(); needPreJoin().joinAsAttendee(); step++; return
                }
                // --join-connecting (TASK-0605): Join now as the button does,
                // the pre-join's Connecting state captured every 150 ms.
                if (Qt.application.arguments.indexOf("--join-connecting") >= 0) {
                    const pj = needPreJoin()
                    console.warn("JOIN prejoin state", JSON.stringify({ micOn: pj.micOn, cameraOn: pj.cameraOn, speakerOn: pj.speakerOn, canJoin: pj.canJoin, online: pj.online, autoMuted: pj.autoMuted, present: pj.presentCount, summary: pj.participantSummary, meetingType: pj.meetingType }))
                    pj.joinNow()
                    harness.connectingShots = 0
                    connectingShot.start()
                    step++; return
                }
                needPreJoin().close(); needPreJoin().join(!noAudio && Qt.application.arguments.indexOf("--join-muted") < 0, !noAudio, cam)
            } else if (step >= 3 && step <= 6 && !callBackend.callState && needPreJoin().visible && !needPreJoin().connecting) {
                // Join with an ID can open the pre-join screen late: join once it's there.
                console.warn("JOIN retry")
                needPreJoin().close(); needPreJoin().join(Qt.application.arguments.indexOf("--join-muted") < 0, true, needPreJoin().cameraOn)
            } else if (step >= 3 && step <= 153 + harness.joinStay && Qt.application.arguments.indexOf("--join-lobby-wait") >= 0) {
                // --join-lobby-wait: held in the lobby (a second account):
                // capture the waiting screen, wait to be admitted (or
                // denied), capture the meeting, then leave.
                const st = callBackend.callState
                if (step % 5 === 3) console.warn("JOIN lobby-wait state", st, "visible", needPreJoin().visible, "lobby", needPreJoin().lobby,
                                                 "chat", callBackend.callThreadId.length > 0, "title", callBackend.callPeer,
                                                 "options", callBackend.callOptionsUrl.length > 0)
                // --join-lobby-data (TASK-0213): once admitted, use the
                // meeting's data channel as it came back after the media
                // moved: live captions on (someone speaks), then take
                // control of whoever presents (as --join-take-control),
                // then captions off. JOIN lobby-data lines; -lobby-*.png.
                if (admittedAt && st === "connected" && Qt.application.arguments.indexOf("--join-lobby-data") >= 0) {
                    const a = step - admittedAt
                    const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-lobby-" + n + ".png")))
                    const caps = () => JSON.parse(callBackend.callCaptionsJson || "[]")
                    const cst = needCallWindow().controlState
                    const log = t => console.warn("JOIN lobby-data", t, "a", a, "captionsOn", callBackend.callCaptionsOn, "captions", caps().length,
                                                  "last", JSON.stringify(caps().slice(-1)).slice(0, 160),
                                                  "presenter", needCallWindow().shareId, "control", JSON.stringify(cst))
                    if (a === 2) { needCallWindow().side = ""; needCallWindow().recordControl("ClosedCaptionsButton"); log("captions asked") }
                    else if (a === 14) { log("captions"); grab("captions") }
                    else if (a > 14 && !harness.controlAsked && cst.capable && needCallWindow().presenting) {
                        harness.controlAsked = step; log("capable"); grab("control-capable")
                        needCallWindow().runControl("ScreensharingControlButton")
                    }
                    else if (harness.controlAsked && step === harness.controlAsked + 1) { needCallWindow().requestControlDialogForTest().confirmed(); needCallWindow().requestControlDialogForTest().close() }
                    else if (harness.controlAsked && step === harness.controlAsked + 2) log("control asked")
                    else if (cst.state === "controlling" && !harness.controlGot) { harness.controlGot = step; log("controlling"); grab("controlling") }
                    else if (harness.controlGot && step === harness.controlGot + 1) {
                        callBackend.controlMouse(0, 0, false, 0.5, 0.5, 0)
                        callBackend.controlMouse(2, 0, true, 0.5, 0.5, 0)
                        callBackend.controlMouse(2, 0, false, 0.5, 0.5, 0)
                    }
                    else if (harness.controlGot && step === harness.controlGot + 2) {
                        // "OST TEST", as --join-take-control types it.
                        harness.controlKeys = [[0x01000020, 50, false], [0x4f, 32, false], [0x4f, 32, true], [0x53, 39, false], [0x53, 39, true], [0x54, 28, false], [0x54, 28, true], [0x01000020, 50, true],
                                              [0x20, 65, false], [0x20, 65, true],
                                              [0x01000020, 50, false], [0x54, 28, false], [0x54, 28, true], [0x45, 26, false], [0x45, 26, true], [0x53, 39, false], [0x53, 39, true], [0x54, 28, false], [0x54, 28, true], [0x01000020, 50, true]]
                        controlKeyTimer.start()
                        log("typing")
                    }
                    else if (harness.controlGot && step === harness.controlGot + 5) { grab("control-typed"); needCallWindow().runControl("ScreensharingControlButton"); log("released") }
                    else if (harness.controlGot && step === harness.controlGot + 7) { log("after release"); needCallWindow().recordControl("ClosedCaptionsButton") }
                    else if (step % 5 === 0) log("wait")
                }
                // --join-frames: each step, the other people's video as
                // decoded (without OST's overlays), -frame-<step>-<key>.png.
                if (admittedAt && st === "connected" && Qt.application.arguments.some(a => a.startsWith("--join-frames"))) {
                    const v = JSON.parse(callBackend.callVideoJson || "{}")
                    for (const k of Object.values(v)) backend.saveVideoFrame(k, window.shotPath.replace(".png", "-frame-" + step + "-" + k + ".png"))
                }
                if (st === "lobby" && step % 5 === 0) needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-inlobby.png")))
                else if (st === "connected" && !admittedAt) { admittedAt = step; console.warn("JOIN lobby-wait admitted at step", step) }
                else if (admittedAt && step === admittedAt + 3) needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-admitted.png")))
                else if ((admittedAt && step === admittedAt + 5 + harness.joinStay) || step === 150 + harness.joinStay) { console.warn("JOIN lobby-wait leaving", st); callBackend.hangUp() }
                else if (st === "ended" || st === "" || st === "idle") { if (step > 4) { console.warn("JOIN lobby-wait done", st); Qt.quit() } }
                // Denied or timed out (the retry screen), or out of time: done.
                else if (callBackend.callEndReason || step === 153 + harness.joinStay) { console.warn("JOIN lobby-wait ending", st, callBackend.callEndReason); if (st === "lobby" || st === "connected") callBackend.hangUp(); Qt.quit() }
            } else if (step === 6) {
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-alone.png")))
                console.warn("JOIN lobby", callBackend.callLobbyJson)
            } else if (step === 8 && Qt.application.arguments.indexOf("--join-camera") >= 0) {
                // --join-camera: turn the camera on in the meeting.
                callBackend.toggleCamera()
            } else if (step >= 3 && step <= 16 && Qt.application.arguments.indexOf("--join-roster") >= 0) {
                // --join-roster (TASK-0603): the People pane as the call
                // connects: its rows (roles, mute, hands of those already
                // there), the search box's focus, an invitee drill-in and
                // back; JOIN roster lines, -roster-*.png.
                const cw = needCallWindow()
                const shot = n => cw.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-roster-" + n + ".png")))
                const pp = cw.peoplePaneForTest()
                if (step === 3) cw.side = "people"
                else if (step === 4 || step === 6 || step === 9) { console.warn("JOIN roster", step, callBackend.callState, pp.stateForTest(), pp.rowsForTest()); shot(step) }
                else if (step === 10) pp.drillForTest("invited")
                else if (step === 11) { console.warn("JOIN roster drill", pp.stateForTest(), pp.rowsForTest()); shot("drill") }
                else if (step === 12) pp.drillForTest("")
                else if (step === 13) { console.warn("JOIN roster back", pp.stateForTest()); shot("back") }
                // Edit display name's dialog (TASK-0623), whether or not the
                // meeting offers it.
                else if (step === 14) { console.warn("JOIN roster canRename", pp.canRename); pp.renameDialogForTest().show(backend.userName) }
                else if (step === 15) shot("rename")
                else if (step === 16) pp.closeMenusForTest()
            } else if (step >= 8 && step <= 24 && Qt.application.arguments.indexOf("--join-people") >= 0) {
                // --join-people: the participant menu on the first guest:
                // capture it, Pin (capture), Unpin, Spotlight (capture),
                // Stop spotlighting, Make an attendee, Make a presenter.
                const g = needCallWindow().others.find(p => p.guest)
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-people-" + n + ".png")))
                if (!g) { if (step === 8) console.warn("JOIN people: no guest"); }
                else if (step === 8) needCallWindow().side = "people"
                else if (step === 9) needCallWindow().participantMenuForTest(g.id)
                else if (step === 10) { shot("menu"); console.warn("JOIN people menu for", g.name) }
                else if (step === 11) { needCallWindow().closeMenusForTest(); needCallWindow().pinPerson(g.id) }
                else if (step === 12) shot("pinned")
                else if (step === 13) { needCallWindow().unpinPerson(g.id); needCallWindow().participantAction("spotlight", g.id, g.name, "") }
                else if (step === 16) { shot("spotlight"); console.warn("JOIN people spotlight", JSON.stringify(needCallWindow().spotlighted.map(p => [p.name, p.spotlight]))) }
                else if (step === 17) needCallWindow().participantAction("unspotlight", g.id, g.name, (needCallWindow().roster.find(p => p.id === g.id) || {}).spotlight || "")
                else if (step === 19) { console.warn("JOIN people after unspotlight", needCallWindow().spotlighted.length); needCallWindow().participantAction("attendee", g.id, g.name, "") }
                else if (step === 21) { console.warn("JOIN people role", (needCallWindow().roster.find(p => p.id === g.id) || {}).role); needCallWindow().participantAction("presenter", g.id, g.name, "") }
                else if (step === 23) console.warn("JOIN people role back", (needCallWindow().roster.find(p => p.id === g.id) || {}).role)
            } else if (step >= 8 && step <= 64 && Qt.application.arguments.indexOf("--join-more") >= 0) {
                // --join-more: the People pane's More actions: capture the
                // menu, disable then allow mic for attendees, lower all
                // hands, save the attendance list, lock the meeting (held
                // ~60 s so the other side can be checked), then unlock.
                // (A capture lands a frame later: close nothing in the same
                // step.)
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-more-" + n + ".png")))
                const log = t => console.warn("JOIN more", t, JSON.stringify({ items: needCallWindow().moreItems.map(i => i.k), locked: callBackend.callMeetingLocked, restrictions: callBackend.callAttendeeRestrictions, hands: needCallWindow().hands }))
                if (step === 8) { needCallWindow().side = "people"; log("start") }
                else if (step === 9) needCallWindow().moreMenuForTest()
                else if (step === 10) shot("menu")
                else if (step === 11) { needCallWindow().closeMenusForTest(); console.warn("JOIN more rows", needCallWindow().peopleRowsForTest()) }
                else if (step === 12) { shot("pane"); needCallWindow().runMoreAction("restrictMic") }
                else if (step === 13) shot("micdlg")
                else if (step === 14) needCallWindow().confirmOpenDialogForTest()
                else if (step === 16) { log("mic restricted"); needCallWindow().moreMenuForTest() }
                else if (step === 17) shot("menu-restricted")
                else if (step === 18) { needCallWindow().closeMenusForTest(); needCallWindow().runMoreAction("allowMic") }
                else if (step === 19) shot("allowdlg")
                else if (step === 20) needCallWindow().confirmOpenDialogForTest()
                else if (step === 22) { log("mic allowed"); needCallWindow().runMoreAction("lowerHands") }
                else if (step === 23) shot("handsdlg")
                else if (step === 24) needCallWindow().confirmOpenDialogForTest()
                else if (step === 26) { log("hands lowered"); needCallWindow().runMoreAction("attendance") }
                else if (step === 27) needCallWindow().runMoreAction("lock")
                else if (step === 28) shot("lockdlg")
                else if (step === 29) needCallWindow().confirmOpenDialogForTest()
                else if (step === 31) { log("locked"); shot("locked") }
                // While locked: Make an attendee / Make a presenter, each
                // after Teams' "Change role?".
                else if (step === 33 || step === 38) {
                    const g = needCallWindow().others.find(p => p.name === "OST Guest 2")
                    if (g) needCallWindow().askRoleForTest(step === 33 ? "attendee" : "presenter", g.id, g.name)
                }
                else if (step === 34 || step === 39) shot(step === 34 ? "demotedlg" : "promotedlg")
                else if (step === 35 || step === 40) needCallWindow().confirmOpenDialogForTest()
                else if (step === 37 || step === 42) console.warn("JOIN more role", JSON.stringify(needCallWindow().others.map(p => [p.name, p.role])))
                else if (step === 60) needCallWindow().runMoreAction("unlock")
                else if (step === 61) shot("unlockdlg")
                else if (step === 62) needCallWindow().confirmOpenDialogForTest()
                else if (step === 64) { log("unlocked"); shot("unlocked") }
            } else if (step >= 8 && step <= 20 && Qt.application.arguments.indexOf("--join-bar") >= 0) {
                // --join-bar: the bar from Teams' layout config: wide (with
                // the Mic tooltip), then narrowed to 700 so controls move
                // into More (captured open), then back.
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-bar-" + n + ".png")))
                const log = t => console.warn("JOIN bar", t, needCallWindow().width, JSON.stringify(needCallWindow().ubar))
                if (step === 8) { needCallWindow().side = "people"; log("wide"); needCallWindow().tipForTest("MicrophoneButton") }
                else if (step === 9) shot("wide")
                else if (step === 10) needCallWindow().width = 700
                else if (step === 12) { log("narrow"); shot("narrow"); needCallWindow().runControl("MoreButton") }
                else if (step === 13) shot("narrow-more")
                else if (step === 14) { needCallWindow().closeMenusForTest(); needCallWindow().width = 900 }
                else if (step === 16) { log("900"); shot("900") }
                else if (step === 17) needCallWindow().width = 1280
                else if (step === 19) { log("restored"); shot("restored") }
            } else if (step >= 8 && step <= Math.min(100, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-share-tray") >= 0) {
                // --join-share-tray: Teams' share tray (TASK-0185): Share
                // opens it, Include sound on, Window (the desktop's picker
                // for windows: pick one within a minute), sharing with the
                // computer's sound mixed in, then Stop sharing. Logs JOIN
                // share lines; pictures -tray, -tray-sound, -sharing.
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png")))
                const log = t => console.warn("JOIN share", t, "sharing", callBackend.callSharing, "sound", callBackend.callShareSound, "include", needCallWindow().shareIncludeSound, "tray", needCallWindow().shareTrayForTest().visible)
                if (step === 8) { needCallWindow().side = ""; needCallWindow().runControl("ShareButton") }
                else if (step === 9) { log("tray"); shot("tray") }
                else if (step === 10) needCallWindow().shareTrayForTest().includeSound = true
                else if (step === 11) { log("include"); shot("tray-sound") }
                // --join-share-sound: no picker (a desktop without one to
                // drive): the computer's sound alone, as Include sound
                // sends it, for 40 s.
                else if (step === 12 && Qt.application.arguments.indexOf("--join-share-sound") >= 0) { needCallWindow().shareTrayForTest().close(); callBackend.setShareSound(true); log("sound only") }
                else if (step === 32 && Qt.application.arguments.indexOf("--join-share-sound") >= 0) { callBackend.setShareSound(false); log("sound off") }
                else if (step === 12) needCallWindow().shareTrayForTest().share("window")
                else if (step > 12 && !harness.shareTrayShared && callBackend.callSharing) { harness.shareTrayShared = step; log("started") }
                else if (harness.shareTrayShared && step === harness.shareTrayShared + 3) { log("sharing"); shot("sharing") }
                else if (harness.shareTrayShared && step === harness.shareTrayShared + 20) { log("stopping"); needCallWindow().runControl("ShareButton") }
                else if (harness.shareTrayShared && step === harness.shareTrayShared + 22) log("stopped")
                else if (step % 5 === 0) log("wait")
            } else if (step >= 8 && step <= Math.min(200, 11 + harness.joinStay) && Qt.application.arguments.some(a => a.startsWith("--join-content-camera"))) {
                // --join-content-camera[=whiteboard|document|video]
                // (TASK-0214): Share ▸ Content from camera ▸ that type
                // (default whiteboard), Teams' setup dialog: its info, Got
                // it, the preview while it looks for the board and once the
                // edges are found, then Share: the processed camera on the
                // screen-sharing line for 20 s (the shared frame saved),
                // then Stop sharing. JOIN ccam lines; pictures -ccam-*.png.
                const a = Qt.application.arguments.find(x => x.startsWith("--join-content-camera"))
                const type = a.indexOf("=") > 0 ? a.slice(a.indexOf("=") + 1) : "whiteboard"
                const dlg = needCallWindow().contentCameraDialogForTest()
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-ccam-" + n + ".png")))
                const log = t => console.warn("JOIN ccam", t, "sharing", callBackend.callSharing, "kind", needCallWindow().shareKind, "dialog", dlg.visible, "info", dlg.infoView,
                                              "detecting", dlg.detecting, "toast", dlg.toast ? dlg.toastText : "", "state", callBackend.contentCameraState())
                if (step === 8) { needCallWindow().side = ""; needCallWindow().runControl("ShareButton"); needCallWindow().shareTrayForTest().drill = "camera" }
                else if (step === 9) { log("tray"); shot("tray") }
                else if (step === 10) { needCallWindow().shareTrayForTest().close(); dlg.openFor(type) }
                else if (step === 11) { log("opened"); shot(dlg.infoView ? "info" : "opened") }
                else if (step === 12) { if (dlg.infoView) dlg.gotIt() }
                else if (step === 14) { log("preview"); shot("looking") }
                else if (step > 14 && !harness.ccamDetected && !harness.ccamShared && (!dlg.detecting || step === 30) && dlg.previewRunning) {
                    harness.ccamDetected = step; log("detected"); shot("detected"); backend.saveVideoFrame("content-camera", window.shotPath.replace(".png", "-ccam-preview.png"))
                }
                else if (harness.ccamDetected && step === harness.ccamDetected + 1 && !harness.ccamShared) dlg.doShare()
                else if (harness.ccamDetected && !harness.ccamShared && callBackend.callSharing) { harness.ccamShared = step; log("shared") }
                else if (harness.ccamShared && step === harness.ccamShared + 3) { log("sharing"); shot("sharing"); backend.saveVideoFrame("content-camera-shared", window.shotPath.replace(".png", "-ccam-shared.png")) }
                else if (harness.ccamShared && step === harness.ccamShared + 10) { log("stopping"); needCallWindow().runControl("ShareButton") }
                else if (harness.ccamShared && step === harness.ccamShared + 12) log("stopped")
                else if (step % 5 === 0) log("wait")
            } else if (step >= 8 && step <= Math.min(400, 11 + harness.joinStay) && Qt.application.arguments.some(a => a.startsWith("--join-content") && !a.startsWith("--join-content-camera"))) {
                // --join-content=<whiteboard|ppt|excel> (TASK-0214): present
                // it (ppt and excel: --join-content-file=<name in your
                // OneDrive's root>, "~" for spaces), capture the stage, move
                // a slide (ppt), then stop near the end. --join-content-watch
                // only watches what others present. CONTENT lines log
                // call_content_json (addresses cut); -content-*.png.
                const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
                const kind = arg("--join-content")
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-content-" + n + ".png")))
                const cut = s => String(s).replace(/https:\/\/[^"\\ ]+/g, u => u.split("?")[0] + (u.indexOf("?") >= 0 ? "?…" : ""))
                const log = t => console.warn("CONTENT", t, cut(callBackend.callContentJson), "shown", needCallWindow().contentShown, "kind", needCallWindow().contentKind, "bar", JSON.stringify(needCallWindow().ubar.bar))
                if (step === 8) { needCallWindow().side = ""; log("joined") }
                else if (step === 10 && kind === "whiteboard") callBackend.contentShareStart("whiteboard", "{}")
                else if (step === 10 && (kind === "ppt" || kind === "excel")) {
                    const people = needCallWindow().others.map(p => String(p.id || "")).filter(i => i.indexOf("8:orgid:") === 0).map(i => i.slice(8))
                    callBackend.contentShareStart(kind, JSON.stringify({ name: arg("--join-content-file").replace(/~/g, " "), people: people }))
                }
                else if (step === 25) { log("presenting"); shot("stage") }
                else if (step === 35) { log("later"); shot("stage-later") }
                else if (step === 40 && kind === "ppt" && Qt.application.arguments.indexOf("--join-content-cameo") < 0) needCallWindow().contentStageForTest().pptNextForTest()
                // --join-content-cameo (ppt): the camera on, then Layout ▸ Cameo, captured.
                else if (step === 28 && kind === "ppt" && Qt.application.arguments.indexOf("--join-content-cameo") >= 0 && !callBackend.callCameraOn) callBackend.toggleCamera()
                else if (step === 36 && kind === "ppt" && Qt.application.arguments.indexOf("--join-content-cameo") >= 0) {
                    console.warn("CONTENT cameo detected", needCallWindow().pptCameoDetected, "camera", needCallWindow().cameraOn)
                    needCallWindow().pptLayout = "Cameo"; callBackend.contentPptCameo(true)
                }
                else if (step === 44 && Qt.application.arguments.indexOf("--join-content-cameo") >= 0) { log("cameo"); shot("cameo") }
                else if (step === 45) { log("moved"); shot("stage-moved") }
                else if (step === 3 + harness.joinStay && kind && needCallWindow().contentState.mine) { log("stopping"); callBackend.contentShareStop() }
                else if (step === 6 + harness.joinStay) { log("stopped"); shot("stopped") }
                else if (step === 10 + harness.joinStay) { log("leaving"); callBackend.hangUp() }
                else if (step % 5 === 0) { log("wait"); if (step % 20 === 0) shot("watch-" + step) }
            } else if (step >= 8 && step <= Math.min(400, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-present") >= 0) {
                // --join-present (TASK-0210): present as Teams. With
                // --join-present-mode=<Weatherperson|SideBySide|NewsAnchor>
                // the camera goes on and the tray's presenter mode is
                // picked (--join-present-bg=<aplBackground_0nn> adds a
                // background); Window opens the desktop's picker (pick a
                // harmless window within a minute). While sharing: the
                // Sharing control bar (expanded, then minimized), control
                // requests accepted (--join-present-accept) or Give control
                // to the first viewer who can take it (--join-present-give),
                // the Layout switched at the end (--join-present-switch=
                // <mode>), then Stop sharing. Logs JOIN present lines;
                // pictures -present-*.png.
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-present-" + n + ".png")))
                const barShot = n => { var b = needCallWindow().sharingBarForTest(); if (b) b.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-present-" + n + ".png"))) }
                const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
                const mode = arg("--join-present-mode")
                const log = t => console.warn("JOIN present", t, "sharing", callBackend.callSharing, "camera", callBackend.callCameraOn, "state", callBackend.callPresentingJson,
                                              "bar", !!needCallWindow().sharingBarForTest(), "expanded", needCallWindow().sharingBarForTest() ? needCallWindow().sharingBarForTest().expanded : false,
                                              "minimized", needCallWindow().minimizedNow)
                const st = needCallWindow().controlState
                // --join-present-admitted: held in a lobby, start once
                // admitted (TASK-0342: the processor's move re-offer).
                if (step === 8 && Qt.application.arguments.indexOf("--join-present-admitted") >= 0 && callBackend.callState !== "connected") {
                    console.warn("JOIN present waiting, state", callBackend.callState); return
                }
                if (step === 8) { needCallWindow().side = ""; if (mode && !callBackend.callCameraOn) callBackend.toggleCamera() }
                // Content from camera's drill-down, captured on the way.
                else if (step === 9) { needCallWindow().runControl("ShareButton"); needCallWindow().shareTrayForTest().drill = "camera" }
                else if (step === 10) shot("tray-camera")
                else if (step === 11) needCallWindow().shareTrayForTest().drill = ""
                else if (step === 12) { if (mode) needCallWindow().shareTrayForTest().pickMode(mode); if (arg("--join-present-bg")) needCallWindow().shareTrayForTest().drill = "backgrounds" }
                else if (step === 13) { log("tray"); shot(arg("--join-present-bg") ? "tray-backgrounds" : "tray") }
                else if (step === 14 && arg("--join-present-bg")) { const b = arg("--join-present-bg"); needCallWindow().shareTrayForTest().pickBackground({ id: b, url: needCallWindow().shareTrayForTest().backgroundUrl(b, false), name: "" }) }
                else if (step === 15 && arg("--join-present-bg")) { shot("tray-background-picked"); needCallWindow().shareTrayForTest().drill = "" }
                else if (step === 16) needCallWindow().shareTrayForTest().share(Qt.application.arguments.indexOf("--join-present-screen") >= 0 ? "screen" : "window")
                else if (step > 16 && !harness.presentStarted && callBackend.callSharing) { harness.presentStarted = step; log("started") }
                else if (harness.presentStarted && step === harness.presentStarted + 1) { log("bar"); barShot("bar") }
                else if (harness.presentStarted && step === harness.presentStarted + 8) { log("bar minimized"); barShot("bar-min") }
                // The bar's Layout menu, open (pinned, expanded).
                else if (harness.presentStarted && mode && step === harness.presentStarted + 10) { const b = needCallWindow().sharingBarForTest(); if (b) { b.pinned = true; b.expanded = true; b.openLayoutMenuForTest() } }
                else if (harness.presentStarted && mode && step === harness.presentStarted + 11) barShot("bar-layout")
                else if (harness.presentStarted && mode && step === harness.presentStarted + 12) { const b = needCallWindow().sharingBarForTest(); if (b) b.closeMenusForTest() }
                else if (harness.presentStarted && step > harness.presentStarted + 8 && step < 9 + harness.joinStay) {
                    // A request comes in: accept it.
                    if (Qt.application.arguments.indexOf("--join-present-accept") >= 0 && st.request && !harness.presentAccepted) {
                        harness.presentAccepted = step; log("request from " + st.request); shot("request")
                        needCallWindow().screenControl("accept", st.request)
                    }
                    // Give control to the first viewer who can take it.
                    if (Qt.application.arguments.indexOf("--join-present-give") >= 0 && !harness.presentGiven && (st.controllable || []).length > 0) {
                        harness.presentGiven = step; log("give to " + st.controllable[0])
                        const b = needCallWindow().sharingBarForTest(); if (b) { b.expanded = true; b.pinned = true }
                        needCallWindow().screenControl("give", st.controllable[0])
                    }
                    if (harness.presentGiven && step === harness.presentGiven + 2) barShot("bar-given")
                    if (arg("--join-present-switch") && step === 1 + harness.joinStay) { needCallWindow().setPresenterMode(arg("--join-present-switch")); log("switched") }
                    // --join-present-annotate: Annotate on the shared screen
                    // (TASK-0214), stopped a little before the share.
                    if (Qt.application.arguments.indexOf("--join-present-annotate") >= 0) {
                        if (step === harness.presentStarted + 10) { needCallWindow().toggleAnnotation(); console.warn("JOIN present annotate start") }
                        if (step % 5 === 0) console.warn("JOIN present annotate", needCallWindow().annotating, "frame", !!needCallWindow().annotationFrameUrl,
                                                         String(callBackend.callContentJson).replace(/https:\/\/[^"\\ ]+/g, u => u.split("?")[0]))
                        if (step === 4 + harness.joinStay && needCallWindow().annotating) { needCallWindow().toggleAnnotation(); console.warn("JOIN present annotate stop") }
                    }
                    if (step % 5 === 0) log("wait")
                }
                else if (harness.presentStarted && step === 9 + harness.joinStay) { log("stopping"); needCallWindow().runControl("ShareButton") }
                else if (harness.presentStarted && step === 11 + harness.joinStay) log("stopped")
                else if (step % 5 === 0) log("wait")
            } else if (step >= 8 && step <= Math.min(400, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-take-control") >= 0) {
                // --join-take-control (TASK-0210): someone else presents;
                // once their screen can be controlled the bar shows Take
                // control: ask (Teams' "Request control?"), and once given
                // control click the middle of their picture and type
                // "OST TEST" there, then Stop control. Captures the stage
                // whenever their presenter mode is on (-control-stage.png).
                // Logs JOIN control lines; pictures -control-*.png.
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-control-" + n + ".png")))
                const st = needCallWindow().controlState
                const log = t => console.warn("JOIN control", t, "presenter", needCallWindow().shareId, "state", callBackend.callPresentingJson, "bar", needCallWindow().ubar.bar.indexOf("ScreensharingControlButton") >= 0)
                if (step === 8) needCallWindow().side = ""
                else if (!harness.controlAsked && st.capable && needCallWindow().presenting) {
                    harness.controlAsked = step; log("capable"); shot("capable")
                    needCallWindow().runControl("ScreensharingControlButton")
                }
                else if (harness.controlAsked && step === harness.controlAsked + 1) { shot("request-dialog"); needCallWindow().requestControlDialogForTest().confirmed(); needCallWindow().requestControlDialogForTest().close() }
                else if (harness.controlAsked && step === harness.controlAsked + 2) { log("asked"); shot("waiting") }
                else if (st.state === "controlling" && !harness.controlGot) { harness.controlGot = step; log("controlling"); shot("controlling") }
                // --join-control-wait=<steps>: wait that long once in
                // control (a sharer's desktop may still be asking).
                else if (harness.controlGot && step === harness.controlGot + 1 + harness.controlWait) {
                    callBackend.controlMouse(0, 0, false, 0.5, 0.5, 0)
                    callBackend.controlMouse(2, 0, true, 0.5, 0.5, 0)
                    callBackend.controlMouse(2, 0, false, 0.5, 0.5, 0)
                }
                else if (harness.controlGot && step === harness.controlGot + 2 + harness.controlWait) {
                    // "OST TEST": Shift for the capitals, then each key.
                    const keys = [[0x01000020, 50, false], [0x4f, 32, false], [0x4f, 32, true], [0x53, 39, false], [0x53, 39, true], [0x54, 28, false], [0x54, 28, true], [0x01000020, 50, true],
                                  [0x20, 65, false], [0x20, 65, true],
                                  [0x01000020, 50, false], [0x54, 28, false], [0x54, 28, true], [0x45, 26, false], [0x45, 26, true], [0x53, 39, false], [0x53, 39, true], [0x54, 28, false], [0x54, 28, true], [0x01000020, 50, true]]
                    // --join-control-text=<text> types that instead: Shift
                    // held across each run of capitals, keys by Qt key
                    // (no scan code).
                    const text = (Qt.application.arguments.find(a => a.startsWith("--join-control-text=")) || "").slice(20)
                    const typed = []
                    let shift = false
                    for (const ch of text) {
                        const up = ch >= "A" && ch <= "Z"
                        if (up !== shift) { typed.push([0x01000020, 0, !up]); shift = up }
                        const k = ch.toUpperCase().charCodeAt(0)
                        typed.push([k, 0, false]); typed.push([k, 0, true])
                    }
                    if (shift) typed.push([0x01000020, 0, true])
                    // As typed: one key event every 100 ms.
                    harness.controlKeys = text ? typed : keys
                    harness.controlTypedAt = step + Math.ceil(harness.controlKeys.length / 10) + 2
                    controlKeyTimer.start()
                    log("typing")
                }
                else if (harness.controlTypedAt && step === harness.controlTypedAt) { shot("typed"); needCallWindow().runControl("ScreensharingControlButton"); log("released") }
                else if (harness.controlTypedAt && step === harness.controlTypedAt + 2) { log("after release"); shot("released") }
                if (needCallWindow().presenting && step % 10 === 0) {
                    log("wait")
                    console.warn("JOIN control composite", JSON.stringify(needCallWindow().presenterCompositeForTest()))
                    shot("stage-" + step)
                }
            } else if (step >= 8 && step <= Math.min(400, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-event") >= 0) {
                // --join-event: a town hall or webinar (TASK-0184): the bar and
                // green room as joined, Q&A (--join-event-qna), Start meeting
                // with its confirmation (--join-event-start), the live bar,
                // then End event with its confirmation (--join-event-end) near
                // the end. Needs --join-stay=90 or more. Logs JOIN event lines;
                // pictures -event-*.
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-event-" + n + ".png")))
                const has = f => Qt.application.arguments.indexOf(f) >= 0
                const log = t => console.warn("JOIN event", t, callBackend.callEventJson, "role", needCallWindow().myRole, "bar", JSON.stringify(needCallWindow().ubar.bar),
                                              "end", JSON.stringify(needCallWindow().ubar.end), "attendees", needCallWindow().attendeeCount, "side", needCallWindow().side,
                                              "stream", callBackend.callStreamJson, JSON.stringify(needCallWindow().streamForTest()), "state", callBackend.callState,
                                              "manage", needCallWindow().manageScreen, "onScreen", needCallWindow().onScreen.length, "split", needCallWindow().leaveSplitForTest(),
                                              "alert", JSON.stringify(needCallWindow().greenRoomAlertTextForTest()), "production", needCallWindow().previewMode, JSON.stringify(needCallWindow().previewForTest()))
                const endAt = 11 + harness.joinStay - 14
                if (step === 8) { needCallWindow().side = ""; log("joined"); shot("green") }
                else if (step === 9 && has("--join-event-qna")) needCallWindow().runControl("YammerQnaButton")
                else if (step === 18 && has("--join-event-qna")) { log("qna"); shot("qna") }
                else if (step === 19) { needCallWindow().side = "people" }
                else if (step === 20) { log("people"); shot("people"); needCallWindow().side = "" }
                else if (step === 21 && has("--join-event-start")) { needCallWindow().runControl("StagingRoomStartMeetingButton"); log("start asked") }
                else if (step === 22 && has("--join-event-start")) { shot("start-dialog"); needCallWindow().startEventForTest() }
                else if (step === 23 && has("--join-event-start")) { log("starting"); shot("starting") }
                // --join-event-spotlight (Manage what attendees see On):
                // the Manage screen's Stage presence on for every other
                // presenter (Bring on screen), off again near the end.
                else if (step === 26 && has("--join-event-spotlight")) {
                    for (const p of needCallWindow().roster.filter(p => p.active !== false && p.id !== needCallWindow().selfId && (p.role || "").toLowerCase() !== "attendee" && !p.bot))
                        needCallWindow().participantAction("spotlight", p.id, p.name || "", "")
                    log("brought on screen")
                }
                else if (step === 30 && has("--join-event-spotlight")) { log("on screen"); shot("on-screen") }
                else if (step === endAt - 4 && has("--join-event-spotlight")) {
                    for (const p of needCallWindow().spotlighted.filter(p => p.id !== needCallWindow().selfId))
                        needCallWindow().participantAction("unspotlight", p.id, p.name || "", p.spotlight || "")
                    log("taken off screen")
                }
                // --join-event-preview ("On with preview"): everyone who
                // manages the screen onto the preview, Send live, then the
                // preview emptied and sent live again near the end.
                else if (step === 26 && has("--join-event-preview")) {
                    for (const p of needCallWindow().roster.filter(p => p.active !== false && (p.role || "").toLowerCase() !== "attendee" && !p.bot))
                        needCallWindow().togglePreview(p.id === needCallWindow().selfId ? needCallWindow().selfEntry : p, true)
                    log("preview filled"); shot("preview")
                }
                else if (step === 27 && has("--join-event-preview")) { needCallWindow().sendLive(); log("send live") }
                else if (step === 31 && has("--join-event-preview")) { log("sent live"); shot("sent-live") }
                else if (step === endAt - 4 && has("--join-event-preview")) { needCallWindow().previewSources = []; needCallWindow().sendLive(); log("live cleared") }
                else if (step === endAt - 2 && has("--join-event-preview")) { log("after clear"); shot("cleared") }
                else if (step === 32) { log("after start"); shot("live") }
                else if (step === endAt && has("--join-event-end")) { needCallWindow().runControl("StagingRoomEndMeetingButton"); log("end asked") }
                else if (step === endAt + 1 && has("--join-event-end")) { shot("end-dialog"); needCallWindow().endEventForTest() }
                else if (step === endAt + 8 && has("--join-event-end")) { log("ended"); shot("ended") }
                else if (step === 11 + harness.joinStay) log("end")
                else if (step > 23 && step % 5 === 0) { log("wait"); if ((needCallWindow().streaming || needCallWindow().previewMode || needCallWindow().manageScreen || needCallWindow().liveSources.length) && step % 15 === 0) shot("stream-" + step) }
            } else if (step >= 8 && step <= Math.min(100, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-copilot") >= 0) {
                // --join-copilot: Copilot in the meeting (TASK-0188, a
                // Copilot-licensed account): the bar's Copilot, Teams'
                // "Start transcription to use Copilot" alert, Start (the
                // spoken-language confirmation, then the transcript), the
                // Copilot pane with the Microsoft 365 Copilot app told the
                // meeting. With --join-copilot-stop the transcript is
                // stopped again at the end. Needs --join-stay=60 or more.
                // Logs JOIN copilot lines; pictures -copilot-*.
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-copilot-" + n + ".png")))
                const log = t => console.warn("JOIN copilot", t, "bar", needCallWindow().ubar.bar.indexOf("MeetingCollabButton") >= 0, "more", needCallWindow().ubar.more.indexOf("MeetingCollabButton") >= 0,
                                              "allowed", needCallWindow().copilotAllowed, "ai", needCallWindow().aiAvailable, "side", needCallWindow().side, "ask", needCallWindow().copilotAskForTest().visible,
                                              "transcribing", needCallWindow().transcribing, "launch", !!needCallWindow().copilotLaunch, "events", JSON.stringify(needCallWindow().copilotEventsForTest()),
                                              "copilotOnly", needCallWindow().copilotOnly, "turnOnAsk", needCallWindow().copilotTurnOnAskForTest(), "copilotRunning", needCallWindow().copilotRunning,
                                              "notice", needCallWindow().copilotNoticeForTest().visible)
                if (step === 8) { needCallWindow().side = ""; log("start"); shot("bar") }
                else if (step === 9) needCallWindow().runControl("MeetingCollabButton")
                else if (step === 10) { log("asked"); shot("ask") }
                else if (step === 11 && needCallWindow().copilotAskForTest().visible) needCallWindow().copilotStartForTest()
                else if (step === 12) { shot("language"); console.warn("JOIN copilot language confirmed", needCallWindow().confirmRecordDialogForTest()) }
                else if (step === 20) { log("pane"); shot("pane"); if (needCallWindow().copilotNoticeForTest().visible) console.warn("JOIN copilot notice shown") }
                else if (step === 30) { log("pane later"); shot("pane-later") }
                else if (step === 50) { log("pane answer"); shot("pane-answer") }
                else if (step === 9 + harness.joinStay && Qt.application.arguments.indexOf("--join-copilot-stop") >= 0 && needCallWindow().transcribing) needCallWindow().recorderCommand("stopTranscription", "", false)
                else if (step === 9 + harness.joinStay && Qt.application.arguments.indexOf("--join-copilot-stop") >= 0 && needCallWindow().copilotRunning) needCallWindow().recorderCommand("stopCopilot", "", false)
                else if (step === 11 + harness.joinStay) log("end")
                else if (step > 12 && step % 5 === 0) log("wait")
            } else if (step >= 8 && step <= 44 && Qt.application.arguments.indexOf("--join-new-controls") >= 0) {
                // --join-new-controls: Teams' New meeting controls (turned on
                // for the test, put back after): the bar at 1280, More with
                // View ▸ / Join info ▸ / Settings ▸, React (raise and lower
                // your hand), a control's right-click menu, Unpin People
                // (bar and More), Reset, then 700 (overflow) and 460 (the
                // compact bar). Needs --join-stay=80 or more.
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-nmc-" + n + ".png")))
                const log = t => console.warn("JOIN nmc", t, needCallWindow().width, "compact", needCallWindow().compactBar, JSON.stringify(needCallWindow().ubar))
                if (step === 8) {
                    harness.nmcWas = settingsBackend.setting("newMeetingControls")
                    settingsBackend.setSetting("newMeetingControls", "true"); needCallWindow().newControls = true
                    needCallWindow().side = ""; needCallWindow().width = 1280
                }
                else if (step === 9) { log("wide"); shot("wide") }
                else if (step === 10) needCallWindow().newMoreForTest()
                else if (step === 11) { shot("more"); console.warn("JOIN nmc more grid", JSON.stringify(needCallWindow().newGridItems.map(e => e.label)), "list", JSON.stringify(needCallWindow().newListItems.map(e => e.label || "|"))) }
                else if (step === 12) needCallWindow().newMoreSubForTest(0)
                else if (step === 13) shot("more-view")
                else if (step === 14) needCallWindow().newMoreSubForTest(1)
                else if (step === 15) shot("more-joininfo")
                else if (step === 16) needCallWindow().newMoreSubForTest(2)
                else if (step === 17) { shot("more-settings"); console.warn("JOIN nmc settings", JSON.stringify(needCallWindow().newListItems[2].submenu.map(e => e.label || "|"))) }
                else if (step === 18) { needCallWindow().closeMenusForTest(); needCallWindow().runControl("ReactionButton") }
                else if (step === 19) shot("react")
                else if (step === 20) needCallWindow().toggleHand()
                else if (step === 22) { shot("react-raised"); console.warn("JOIN nmc hand", needCallWindow().handRaised, callBackend.callHandRaised) }
                else if (step === 23) needCallWindow().toggleHand()
                else if (step === 25) { console.warn("JOIN nmc hand lowered", !callBackend.callHandRaised); needCallWindow().closeMenusForTest(); needCallWindow().controlMenuForTest("ChatButton") }
                else if (step === 26) { shot("arrange-chat"); console.warn("JOIN nmc arrange", JSON.stringify(needCallWindow().arrangeMenuForTest().items.map(e => e.label || "|"))) }
                else if (step === 27) { needCallWindow().closeMenusForTest(); needCallWindow().arrangeForTest("unpin", "RosterButton") }
                else if (step === 28) { log("unpinned"); shot("unpinned"); needCallWindow().newMoreForTest() }
                else if (step === 29) shot("unpinned-more")
                else if (step === 30) { needCallWindow().closeMenusForTest(); needCallWindow().arrangeForTest("reset", "") }
                else if (step === 31) { log("reset"); needCallWindow().width = 700 }
                else if (step === 33) { log("700"); shot("700"); needCallWindow().newMoreForTest() }
                else if (step === 34) shot("700-more")
                else if (step === 35) { needCallWindow().closeMenusForTest(); needCallWindow().width = 460 }
                else if (step === 37) { log("460"); shot("460") }
                else if (step === 38) needCallWindow().width = 1280
                else if (step === 40) {
                    settingsBackend.setSetting("newMeetingControls", harness.nmcWas); needCallWindow().newControls = harness.nmcWas === "true"
                    log("restored")
                }
                else if (step === 41) shot("restored")
            } else if (step >= 8 && step <= Math.min(80, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-nmc-drag") >= 0) {
                // --join-nmc-drag (TASK-0208): the new controls (on for the
                // test, put back after) at 856 wide, as Teams on winpc:
                // drag Chat right past People (reorder), Chat onto More
                // (unpin), Chat from More's grid back onto the bar (pin),
                // People over Mic (not allowed), Copilot and Escape
                // (cancelled); each captured mid-drag and after the drop.
                // Then (steps 40–70) it waits for a real drag from outside:
                // the log gives Chat's and More's screen points. JOIN drag
                // lines; -drag-*.png. Needs --join-stay=150.
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-drag-" + n + ".png")))
                const bar = () => needCallWindow().ubar.bar.filter(n => n !== "|").join(",")
                const at = n => needCallWindow().centerForTest(n)
                const log = t => console.warn("JOIN drag", t, "zone", needCallWindow().dragZone, "bar", bar(), "grid", JSON.stringify(needCallWindow().newGridItems.map(e => e.label)),
                                              "saved", settingsBackend.setting("meetingControlsLayouts"))
                const p = (q, dx, dy) => Qt.point(q.x + dx, q.y + dy)
                if (step === 8) {
                    harness.nmcWas = settingsBackend.setting("newMeetingControls")
                    settingsBackend.setSetting("newMeetingControls", "true"); needCallWindow().newControls = true
                    needCallWindow().arrangeForTest("reset", ""); needCallWindow().side = ""; needCallWindow().width = 856
                }
                else if (step === 9) { log("start"); shot("start") }
                else if (step === 10) { const c = at("ChatButton"); needCallWindow().dragForTest("ChatButton", "bar", [c, p(c, 20, 0), p(c, 70, 0)], false) }
                else if (step === 11) { log("reorder over People"); shot("reorder") }
                else if (step === 12) needCallWindow().dragEndForTest(true)
                else if (step === 13) { log("reordered"); shot("reordered") }
                else if (step === 14) { const c = at("ChatButton"), m = at("MoreButton"); needCallWindow().dragForTest("ChatButton", "bar", [c, p(c, 10, 0), m], false) }
                else if (step === 15) { log("over More"); shot("unpin") }
                else if (step === 16) needCallWindow().dragEndForTest(true)
                else if (step === 17) { log("unpinned"); needCallWindow().newMoreForTest() }
                else if (step === 18) shot("unpinned-more")
                else if (step === 19) { const g = needCallWindow().gridCenterForTest("ChatButton"); const r = at("RosterButton"); needCallWindow().dragForTest("ChatButton", "grid", [g, p(g, -10, -10), p(r, -10, 0)], false) }
                else if (step === 20) { log("pin over People"); shot("pin") }
                else if (step === 21) { needCallWindow().dragEndForTest(true); needCallWindow().closeMenusForTest() }
                else if (step === 22) { log("pinned"); shot("pinned") }
                else if (step === 23) { const r = at("RosterButton"), m = at("MicrophoneButton"); needCallWindow().dragForTest("RosterButton", "bar", [r, p(r, -10, 0), m], false) }
                else if (step === 24) { log("over Mic"); shot("blocked") }
                else if (step === 25) needCallWindow().dragEndForTest(true)
                else if (step === 26) { log("after blocked drop"); const c = at("MeetingCollabButton").x ? at("MeetingCollabButton") : at("OrganizerControlButton"); needCallWindow().dragForTest(needCallWindow().ubar.bar.indexOf("MeetingCollabButton") >= 0 ? "MeetingCollabButton" : "OrganizerControlButton", "bar", [c, p(c, -60, 0)], false) }
                else if (step === 27) { log("before Escape"); needCallWindow().dragEndForTest("escape") }
                else if (step === 28) { log("escaped"); shot("escaped") }
                else if (step === 30) { needCallWindow().arrangeForTest("reset", ""); log("reset") }
                else if (step === 32) {
                    const g = n => { var c = at(n); var s = needCallWindow().contentItem.mapToGlobal(c.x, c.y); return Math.round(s.x) + "," + Math.round(s.y) }
                    console.warn("JOIN drag screen", "chat", g("ChatButton"), "people", g("RosterButton"), "more", g("MoreButton"), "copilot", g("MeetingCollabButton"))
                }
                else if (step >= 34 && step <= 70 && step % 4 === 0) log("real")
                else if (step === 71) { log("after real"); needCallWindow().arrangeForTest("reset", "") }
                else if (step === 72) { settingsBackend.setSetting("newMeetingControls", harness.nmcWas); needCallWindow().newControls = harness.nmcWas === "true"; log("restored") }
            } else if (step >= 8 && step <= 30 && Qt.application.arguments.indexOf("--join-keys") >= 0) {
                // --join-keys: log the state each step while keys are sent
                // from outside (Teams' call shortcuts).
                if (step === 8) { needCallWindow().raise(); needCallWindow().requestActivate() }
                console.warn("JOIN keys", step, JSON.stringify({ muted: callBackend.callMuted, hand: needCallWindow().handRaised, camera: callBackend.callCameraOn, state: callBackend.callState, talk: needCallWindow().talkHeld }))
            } else if (step >= 8 && step <= 24 && Qt.application.arguments.indexOf("--join-video-flyout") >= 0) {
                // --join-video-flyout: Camera ▾ with the preview (captured),
                // then the camera on and switched to the second camera and
                // back (captured), then off.
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-video-" + n + ".png")))
                if (step === 8) needCallWindow().videoOptionsForTest()
                else if (step === 10) { shot("flyout"); console.warn("JOIN video devices", callBackend.videoDevices()) }
                else if (step === 11) needCallWindow().closeMenusForTest()
                else if (step === 12) callBackend.toggleCamera()
                else if (step === 15) { shot("on-a"); console.warn("JOIN video camera on", callBackend.callCameraOn) }
                else if (step === 16) callBackend.setCameraDevice("/dev/video21")
                else if (step === 19) shot("on-b")
                else if (step === 20) callBackend.setCameraDevice("/dev/video20")
                else if (step === 22) { shot("on-a2"); callBackend.toggleCamera() }
                else if (step === 23) needCallWindow().audioOptionsForTest()
                else if (step === 24) shot("audio-flyout")
            } else if (step >= 9 && step <= Math.min(11 + harness.joinStay, 400) && Qt.application.arguments.indexOf("--join-record-both") >= 0) {
                // --join-record-both [--join-record-secs=<s>, default 90]:
                // Record and transcribe (recording and the transcript
                // together, as Teams' "Start recording"), kept that long,
                // then stopped; the recorder's state logged every 4 steps.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-recboth-" + n + ".png")))
                const st = () => console.warn("JOIN recboth", step, "state", JSON.stringify(callBackend.callRecordingState), callBackend.callRecordingTip)
                const secs = parseInt((Qt.application.arguments.find(a => a.startsWith("--join-record-secs=")) || "--join-record-secs=90").slice(19))
                const stopAt = 14 + Math.round(secs / 2)
                if (step === 10) needCallWindow().recordControl("RecordingButton")
                else if (step === 11) grab("dialog")
                else if (step === 12) console.warn("JOIN recboth start", needCallWindow().confirmRecordDialogForTest())
                else if (step === 16) { st(); grab("recording") }
                else if (step === stopAt) { st(); needCallWindow().recordControl("RecordingButton") }
                else if (step === stopAt + 1) grab("dialog-stop")
                else if (step === stopAt + 2) console.warn("JOIN recboth stop", needCallWindow().confirmRecordDialogForTest())
                else if (step === stopAt + 6) { st(); grab("stopped") }
                else if (step % 4 === 0) st()
            } else if (step >= 9 && step <= 60 && Qt.application.arguments.indexOf("--join-record") >= 0) {
                // --join-record: Record and transcribe from the More menu:
                // start transcription (dialog), stop it, start recording
                // (dialog), stop it; the menu and dialogs captured, the
                // recorder's state logged as the roster reports it.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-rec-" + n + ".png")))
                const st = () => console.warn("JOIN rec", step, "state", JSON.stringify(callBackend.callRecordingState), callBackend.callRecordingTip)
                const plan = {
                    9: () => needCallWindow().recordMenuForTest(), 10: () => grab("menu-idle"), 11: () => needCallWindow().closeMoreForTest(),
                    12: () => needCallWindow().recordControl("TranscriptButton"), 13: () => grab("dialog-transcription"),
                    14: () => console.warn("JOIN rec confirm", needCallWindow().confirmRecordDialogForTest()),
                    22: () => { st(); needCallWindow().recordMenuForTest() }, 23: () => grab("menu-transcribing"), 24: () => needCallWindow().closeMoreForTest(),
                    25: () => needCallWindow().recordControl("RecordingButton"), 26: () => grab("dialog-recording-only"), 27: () => needCallWindow().cancelRecordDialogForTest(),
                    28: () => needCallWindow().recordControl("TranscriptButton"), 29: () => grab("dialog-stop-transcription"),
                    30: () => console.warn("JOIN rec confirm", needCallWindow().confirmRecordDialogForTest()),
                    38: () => { st(); needCallWindow().recordControl("RecordingButton") }, 39: () => grab("dialog-recording"),
                    40: () => console.warn("JOIN rec confirm", needCallWindow().confirmRecordDialogForTest()),
                    50: () => { st(); needCallWindow().recordMenuForTest() }, 51: () => grab("menu-recording"), 52: () => needCallWindow().closeMoreForTest(),
                    53: () => needCallWindow().recordControl("RecordingButton"), 54: () => grab("dialog-stop-recording"),
                    55: () => console.warn("JOIN rec confirm", needCallWindow().confirmRecordDialogForTest()),
                    60: () => st()
                }
                if (plan[step]) plan[step]()
                else if (step % 4 === 0) st()
            } else if (step >= 9 && step <= Math.min(46, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-captions") >= 0) {
                // --join-captions: Language and speech ▸ Show live captions,
                // the empty window, live captions (a guest speaks from
                // outside), the settings menu, Caption styles at Large,
                // then captions off.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-cc-" + n + ".png")))
                const st = () => console.warn("JOIN captions", step, "on", callBackend.callCaptionsOn, "n", JSON.parse(callBackend.callCaptionsJson || "[]").length,
                                               "acc", callBackend.callAccessibilityJson.slice(0, 120))
                const plan = {
                    9: () => needCallWindow().moreSubmenuForTest("LanguageSpeechMenuControl"), 10: () => grab("menu-off"), 11: () => needCallWindow().closeMoreForTest(),
                    12: () => needCallWindow().recordControl("ClosedCaptionsButton"),
                    14: () => { st(); grab("empty") },
                    28: () => { st(); grab("live") },
                    30: () => needCallWindow().captionSettingsForTest(), 31: () => grab("settings"), 32: () => needCallWindow().closeCaptionSettingsForTest(),
                    33: () => needCallWindow().side = "captionStyles",
                    34: () => needCallWindow().saveCaptionStyles(Object.assign({}, needCallWindow().captionStyles, { fontSize: "Large" })),
                    35: () => grab("large"),
                    36: () => needCallWindow().saveCaptionStyles(Object.assign({}, needCallWindow().captionStyles, { fontSize: "Medium" })),
                    37: () => { needCallWindow().side = ""; needCallWindow().moreSubmenuForTest("LanguageSpeechMenuControl") }, 38: () => grab("menu-on"), 39: () => needCallWindow().closeMoreForTest(),
                    40: () => needCallWindow().recordControl("ClosedCaptionsButton"),
                    44: () => { st(); grab("off") }
                }
                if (plan[step]) plan[step]()
                else if (step % 3 === 0) st()
            } else if (step >= 9 && step <= Math.min(50, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-transcript-start") >= 0) {
                // --join-transcript-start: stop a running transcript, start
                // one (Teams then opens the Transcript pane for you), then
                // stop it again; the pane captured once it opened.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-ts-" + n + ".png")))
                const st = () => console.warn("JOIN tstart", step, "state", callBackend.callRecordingState, "side", JSON.stringify(needCallWindow().side))
                const plan = {
                    9: () => { st(); if (needCallWindow().transcribing) { needCallWindow().recordControl("TranscriptButton"); needCallWindow().confirmRecordDialogForTest() } },
                    18: () => { st(); needCallWindow().side = ""; needCallWindow().recordControl("TranscriptButton") },
                    19: () => console.warn("JOIN tstart confirm", needCallWindow().confirmRecordDialogForTest()),
                    30: () => { st(); grab("opened") },
                    34: () => { needCallWindow().recordControl("TranscriptButton"); console.warn("JOIN tstart stop", needCallWindow().confirmRecordDialogForTest()) },
                    44: () => { st(); grab("stopped") }
                }
                if (plan[step]) plan[step]()
                else if (step % 3 === 0) st()
            } else if (step >= 9 && step <= Math.min(40, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-transcript") >= 0) {
                // --join-transcript: More ▸ Record and transcribe ▸ Show
                // transcript, the pane captured with the stored history,
                // then again after live speech, scrolled up (Go to current),
                // and the menu with Hide transcript checked.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-tr-" + n + ".png")))
                const rows = () => { var t = callBackend.callTranscriptJson ? JSON.parse(callBackend.callTranscriptJson) : []
                    console.warn("JOIN transcript", step, "rows", t.length, "speech", t.filter(e => e.kind === "speech").length,
                                 "last", JSON.stringify(t.slice(-2))) }
                const plan = {
                    9: () => needCallWindow().recordMenuForTest(), 10: () => grab("menu-closed"), 11: () => needCallWindow().closeMoreForTest(),
                    12: () => needCallWindow().recordControl("TranscriptPanelButton"),
                    16: () => { rows(); grab("history") },
                    30: () => { rows(); grab("live") },
                    32: () => needCallWindow().transcriptScrollTopForTest(), 33: () => grab("scrolled"),
                    35: () => needCallWindow().recordMenuForTest(), 36: () => grab("menu-open"), 37: () => needCallWindow().closeMoreForTest(),
                    40: () => rows()
                }
                if (plan[step]) plan[step]()
                else if (step % 3 === 0) rows()
            } else if (step >= 9 && step <= Math.min(26, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-captions-popout") >= 0) {
                // --join-captions-popout: captions on, popped out into their
                // own window (captured), popped back in, off.
                const pw = needCallWindow().captionsPopoutForTest()
                const plan = {
                    9: () => needCallWindow().recordControl("ClosedCaptionsButton"),
                    13: () => needCallWindow().captionsPoppedOut = true,
                    17: () => console.warn("JOIN popout", pw.visible, pw.width, pw.height, pw.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-popout.png")))),
                    18: () => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-popout-main.png"))),
                    20: () => pw.popIn(),
                    22: () => { console.warn("JOIN popped in", pw.visible, needCallWindow().captionsPoppedOut); needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-popin.png"))) },
                    24: () => needCallWindow().recordControl("ClosedCaptionsButton")
                }
                if (plan[step]) plan[step]()
            } else if (step >= 9 && step <= Math.min(40, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-muted-speech") >= 0) {
                // --join-muted-speech: joined muted while speech plays into
                // the mic: Teams' "Your microphone is muted" shows; Close
                // hides it until the next time.
                console.warn("JOIN speech", step, "muted", needCallWindow().muted, "speaking", callBackend.callSpeakingWhileMuted,
                             "shown", needCallWindow().speakingNoticeShown)
                if (needCallWindow().speakingNoticeShown && !harness.speechShot) {
                    harness.speechShot = true
                    needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-speech.png")))
                }
                if (step === 24 && needCallWindow().speakingNoticeShown) needCallWindow().speakingNoticeClosed = true
                // Accessibility ▸ Muted notification off, then on again.
                if (step === 28) needCallWindow().accessibilityPaneForTest().mutedNoticeToggled(false)
                if (step === 29 || step === 33) console.warn("JOIN speech setting", settingsBackend.setting("showMutedNotice"), needCallWindow().showMutedNotice)
                if (step === 32) needCallWindow().accessibilityPaneForTest().mutedNoticeToggled(true)
            } else if (step >= 9 && step <= Math.min(60, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-rtt") >= 0) {
                // --join-rtt: Language and speech ▸ Turn on RTT for this
                // call, its dialog, the card, typing (a line ended by Enter,
                // one by 3 s idle), the "…" menu and the pop-out; someone
                // else's RTT is typed in Teams meanwhile.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-rtt-" + n + ".png")))
                const box = () => needCallWindow().captionsWindowForTest().rttBoxForTest
                const rows = () => console.warn("JOIN rtt", step, "on", callBackend.callRttOn, "initiator", callBackend.callRttInitiator,
                                                "rows", callBackend.callCaptionsJson)
                const pw = needCallWindow().captionsPopoutForTest()
                const plan = {
                    9: () => needCallWindow().moreSubmenuForTest("LanguageSpeechMenuControl"), 10: () => grab("menu"),
                    11: () => { needCallWindow().closeMoreForTest(); needCallWindow().recordControl("RealTimeTextButton") },
                    12: () => grab("dialog"),
                    13: () => { var d = needCallWindow().rttAskForTest(); d.close(); d.confirmed() },
                    15: () => { grab("card"); rows() },
                    16: () => box().typeForTest("Hello from OST"),
                    17: () => { grab("typing"); rows() },
                    18: () => box().enterForTest(),
                    19: () => { grab("ended"); rows() },
                    20: () => box().typeForTest("Idle line"),
                    23: () => { grab("idle"); rows() },
                    24: () => needCallWindow().captionSettingsForTest(), 25: () => grab("overflow"),
                    26: () => needCallWindow().closeCaptionSettingsForTest(),
                    27: () => { box().typeForTest("   "); box().enterForTest() },
                    28: () => { grab("spaces"); console.warn("JOIN rtt bar", box().barForTest()) },
                    29: () => needCallWindow().moreSubmenuForTest("LanguageSpeechMenuControl"), 30: () => grab("menu-on"),
                    31: () => needCallWindow().closeMoreForTest(),
                    32: () => needCallWindow().captionsPoppedOut = true,
                    34: () => console.warn("JOIN rtt popout", pw.visible, pw.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-rtt-popout.png")))),
                    36: () => pw.popIn(),
                    // Kept in the box while Teams (the same account) types.
                    37: () => { box().typeForTest("Will be cleared"); box().holdForTest() },
                    60: () => rows()
                }
                if (plan[step]) plan[step]()
                else if (step > 36 && step % 4 === 0) {
                    rows(); grab("live-" + step)
                    console.warn("JOIN rtt box", JSON.stringify(box().textForTest()), "bar", box().barForTest())
                }
            } else if (step >= 9 && step <= Math.min(52, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-timer-remote") >= 0) {
                // --join-timer-remote: watch while Teams (winpc) resumes and
                // pauses it, then a 10 s timer runs out here: "Time's up!",
                // the red count, Cancel timer for everyone.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-timer-" + n + ".png")))
                const ts = needCallWindow().timerStripForTest()
                console.warn("JOIN timerr", step, "visible", ts.visible, "state", ts.timerState, "display", ts.display, "over", ts.overTime)
                const plan = {
                    9: () => { if (!needCallWindow().timerVisible) needCallWindow().toggleTimer() },
                    14: () => grab("remote-a"), 20: () => grab("remote-b"),
                    24: () => ts.action("startWith", 10000),
                    32: () => grab("overtime"),
                    34: () => ts.action("cancelOverTime", 0), 37: () => grab("after"),
                    38: () => ts.action("startWith", 90000), 41: () => ts.action("pause", 0)
                }
                if (plan[step]) plan[step]()
            } else if (step >= 9 && step <= Math.min(52, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-timer") >= 0) {
                // --join-timer: the meeting timer as received, its popover,
                // then resume, pause, +1 min, cancel, a new 1:30 timer and
                // pause, each sent to Teams (winpc shows the same).
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-timer-" + n + ".png")))
                const ts = needCallWindow().timerStripForTest()
                const log = n => console.warn("JOIN timer", step, n, "visible", ts.visible, "state", ts.timerState, "display", ts.display, "seq", needCallWindow().timerData ? needCallWindow().timerData.sequence : -1)
                const act = (n, a) => { log("act " + n); ts.action(n, a || 0) }
                const plan = {
                    9: () => { if (!needCallWindow().timerVisible) needCallWindow().toggleTimer(); log("start") }, 10: () => grab("strip"),
                    11: () => ts.openControls(), 12: () => grab("popover"), 13: () => ts.popupForTest.close(),
                    14: () => act("resume"), 17: () => { log("resumed"); grab("running") },
                    19: () => act("pause"), 22: () => { log("paused"); grab("paused") },
                    24: () => act("add", 1), 27: () => { log("added"); grab("added") },
                    29: () => act("cancel"), 32: () => { log("cancelled"); grab("cancelled") },
                    33: () => ts.openControls(), 34: () => grab("setup"), 35: () => ts.popupForTest.close(),
                    36: () => act("startWith", 90000), 39: () => { log("new"); grab("new") },
                    42: () => act("pause"), 45: () => log("end")
                }
                if (plan[step]) plan[step]()
            } else if (step >= 9 && step <= Math.min(70, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-call-health-share") >= 0) {
                // --join-call-health-share: Call health open, then share
                // (the desktop's picker asks what: the kitty OST-share-test
                // window), the Screen Sharing card and page, stop sharing.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-health-" + n + ".png")))
                const pane = needCallWindow().callHealthPaneForTest()
                const log = n => console.warn("JOIN health", step, n, pane.page, "sharing", callBackend.callSharing, callBackend.callHealthJson)
                const plan = {
                    9: () => needCallWindow().recordControl("CallHealth"),
                    10: () => callBackend.toggleShare(),
                    // The picker waits for a person: a minute to choose.
                    55: () => { log("root-share"); grab("root-share") },
                    56: () => pane.pageForTest("ScreenSharing"), 57: () => { log("share"); grab("share-on") },
                    58: () => { if (callBackend.callSharing) callBackend.toggleShare() },
                    61: () => { pane.pageForTest(""); log("off"); grab("share-off") }
                }
                if (plan[step]) plan[step]()
            } else if (step >= 9 && step <= Math.min(60, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-call-health") >= 0) {
                // --join-call-health: More ▸ Settings ▸ Call health muted,
                // then the camera on (the v4l2loopback test camera), each
                // detail page, the mic on (Guest audio is what's heard)
                // and off again, camera off.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-health-" + n + ".png")))
                const pane = needCallWindow().callHealthPaneForTest()
                const log = n => console.warn("JOIN health", step, n, pane.page, callBackend.callHealthJson)
                const plan = {
                    9: () => needCallWindow().moreSubmenuForTest("SettingsMenuControl"), 10: () => grab("menu"),
                    11: () => { needCallWindow().closeMenusForTest(); needCallWindow().recordControl("CallHealth") },
                    13: () => { log("root"); grab("root") },
                    14: () => { callBackend.setCameraDevice("/dev/video20"); callBackend.toggleCamera() },
                    26: () => { log("camera"); grab("root-camera") },
                    27: () => pane.pageForTest("Network"), 28: () => { log("net"); grab("network") },
                    29: () => pane.pageForTest("Audio"), 30: () => grab("audio"),
                    31: () => pane.pageForTest("Video"), 32: () => { log("video"); grab("video") },
                    33: () => pane.pageForTest("ScreenSharing"), 34: () => grab("share"),
                    35: () => { pane.pageForTest(""); callBackend.toggleMute() },
                    50: () => { log("mic"); grab("root-mic") },
                    51: () => pane.pageForTest("Audio"), 52: () => { log("audio-mic"); grab("audio-mic") },
                    53: () => callBackend.toggleMute(),
                    54: () => { callBackend.toggleCamera(); pane.pageForTest("") },
                    56: () => { log("off"); grab("root-off") }
                }
                if (plan[step]) plan[step]()
            } else if (step >= 9 && step <= Math.min(18, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-report-person") >= 0) {
                // --join-report-person: a guest's ··· menu, Report, Teams'
                // "Report this person" dialog, then Cancel. Never sends.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-reportp-" + n + ".png")))
                const g = needCallWindow().others.find(p => p.guest)
                const d = needCallWindow().meetingReportForTest()
                const plan = {
                    9: () => { needCallWindow().side = "people" },
                    10: () => { if (g) needCallWindow().participantMenuForTest(g.id); else console.warn("JOIN reportp: no guest") },
                    11: () => grab("menu"),
                    12: () => { needCallWindow().closeMenusForTest(); if (g) needCallWindow().openPersonReport(g.id, g.name) },
                    13: () => grab("dialog"),
                    14: () => { console.warn("JOIN reportp", d.personMode, JSON.stringify(d.person), d.width, d.height, JSON.stringify(d.chosen)); d.close() }
                }
                if (plan[step]) plan[step]()
            } else if (step >= 9 && step <= Math.min(18, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-report") >= 0) {
                // --join-report: More ▸ Report a concern, its picker, a
                // participant chosen, then Cancel. Never sends a report.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-report-" + n + ".png")))
                const d = needCallWindow().meetingReportForTest()
                const plan = {
                    9: () => needCallWindow().runControl("ReportMeetingButton"), 11: () => grab("dialog"),
                    12: () => d.openListForTest(), 13: () => grab("list"),
                    14: () => d.chooseFirstForTest(), 15: () => grab("chosen"),
                    16: () => { console.warn("JOIN report people", JSON.stringify(d.people), "meeting", JSON.stringify(d.meeting)); d.close() }
                }
                if (plan[step]) plan[step]()
            } else if (step >= 9 && step <= Math.min(30, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-help") >= 0) {
                // --join-help: More ▸ Help: the window, its app header and
                // menu, Settings and more, pinned on top and back; then the
                // menu's About and Share app (in the Help window).
                const hw = needCallWindow().helpWindowForTest()
                const grab = n => hw.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-help-" + n + ".png")))
                const plan = {
                    9: () => needCallWindow().runControl("MeetingHelpButton"),
                    14: () => grab("window"),
                    15: () => hw.appForTest.moreMenuForTest(), 16: () => grab("appmenu"),
                    17: () => { hw.appForTest.moreMenuForTest(); hw.titleBarForTest.settingsMenuForTest() }, 18: () => grab("settings"),
                    19: () => { hw.titleBarForTest.togglePin(); console.warn("JOIN help pinned", hw.pinned, (hw.flags & Qt.WindowStaysOnTopHint) !== 0) },
                    20: () => { hw.titleBarForTest.togglePin(); console.warn("JOIN help pinned", hw.pinned, hw.appForTest.tileUrl.slice(0, 80)) },
                    21: () => hw.appForTest.aboutForTest().show(hw.appForTest.appId), 24: () => grab("about"),
                    25: () => { hw.appForTest.aboutForTest().close(); hw.appForTest.shareFormForTest().start(hw.appForTest.appId) }, 27: () => grab("share"),
                    28: () => { hw.appForTest.shareFormForTest().close(); hw.close() }
                }
                if (plan[step]) plan[step]()
            } else if (step >= 9 && step <= Math.min(27, 11 + harness.joinStay) && Qt.application.arguments.indexOf("--join-accessibility") >= 0) {
                // --join-accessibility: More ▸ Settings ▸, then the
                // Accessibility pane.
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-acc-" + n + ".png")))
                const plan = {
                    9: () => needCallWindow().moreSubmenuForTest("SettingsMenuControl"), 10: () => grab("menu"), 11: () => needCallWindow().closeMoreForTest(),
                    12: () => needCallWindow().recordControl("AccessibilitySettingsButton"), 14: () => grab("pane"),
                    15: () => { needCallWindow().recordControl("MuteNotificationsButton"); console.warn("JOIN notifications muted", callBackend.callNotificationsMuted) },
                    16: () => needCallWindow().moreSubmenuForTest("SettingsMenuControl"), 17: () => grab("menu-muted"), 18: () => needCallWindow().closeMoreForTest(),
                    19: () => { needCallWindow().recordControl("MuteNotificationsButton"); console.warn("JOIN notifications muted", callBackend.callNotificationsMuted) },
                    20: () => needCallWindow().runControl("MeetingHelpButton"),
                    21: () => console.warn("JOIN help", needCallWindow().helpWindowForTest().visible, needCallWindow().helpWindowForTest().width, needCallWindow().helpUrl("helpappmeetings").slice(0, 120)),
                    26: () => console.warn("JOIN help grab", needCallWindow().helpWindowForTest().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-acc-help.png"))), needCallWindow().helpWindowForTest().visible),
                    27: () => needCallWindow().helpWindowForTest().close()
                }
                if (plan[step]) plan[step]()
            } else if (step >= 9 && step <= 16 && Qt.application.arguments.indexOf("--join-audio-pane") >= 0) {
                // --join-audio-pane: More > Audio settings, captured at the
                // top and the end; then music mode on (captured, and the
                // encoder retunes), then off again.
                const pane = needCallWindow().audioPaneForTest()
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-audio-" + n + ".png")))
                if (step === 9) needCallWindow().runControl("AudioSettingsButton")
                else if (step === 10) grab("top")
                else if (step === 11) pane.scrollToEndForTest()
                else if (step === 12) grab("end")
                else if (step === 13) { pane.setMusic(true); console.warn("JOIN audio music on, ns", pane.noiseSuppression) }
                else if (step === 14) { pane.scrollToEndForTest(); grab("music") }
                else if (step === 15) { pane.setMusic(false); console.warn("JOIN audio music off, ns", pane.noiseSuppression) }
                else grab("after")
            } else if (step === 9 && Qt.application.arguments.indexOf("--join-info") >= 0) {
                // --join-info: open More > Meeting info, capture it (step
                // 11), press Copy join info and capture again (step 12).
                needCallWindow().runControl("MeetingInfoButton")
            } else if (step === 11 && Qt.application.arguments.indexOf("--join-info") >= 0) {
                console.warn("JOIN info", callBackend.callMeetingInfoJson.slice(0, 400))
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-info.png")))
                callBackend.copyMeetingJoinInfo()
            } else if (step >= 8 && step < 12 + harness.joinStay && Qt.application.arguments.indexOf("--join-ai") >= 0) {
                const st = [callBackend.callAiIndicator, callBackend.callAiAvailable, callBackend.callAiOn, callBackend.callAiFacilitator, callBackend.callRecordingState, callBackend.callRecordingTip].join(",")
                if (st !== harness.aiLogged) {
                    console.warn("JOIN ai", step, "indicator,available,on,facilitator,recording,tip =", st)
                    harness.aiLogged = st
                    aiShot.tag = (callBackend.callAiOn ? "on" : "off") + step
                    aiShot.phase = 0
                    aiShot.restart()
                }
            } else if (step >= 8 && step <= 14 && Qt.application.arguments.indexOf("--join-nsi-feedback") >= 0) {
                // --join-nsi-feedback (with --cqf-always to opt in and ask
                // every time): the bars and their popover with "Was this
                // accurate?" (captured), then "This was not accurate", which
                // opens Report a problem (its text and details logged); the
                // popover again (the prompt is back), "This was accurate".
                const pop = needCallWindow().networkPopoverItemForTest()
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-nsi-" + n + ".png")))
                if (step === 8) { console.warn("JOIN nsifb visible", needCallWindow().nsiVisible, "always", needCallWindow().nsiAlways, "prompt", needCallWindow().nsiFeedback); grab("tile"); needCallWindow().networkPopoverForTest() }
                else if (step === 9) { console.warn("JOIN nsifb popover", pop.opened, "x,y,w,h", pop.x, pop.y, pop.width, pop.height, "prompt", pop.prompt); grab("popover") }
                else if (step === 10) pop.answerForTest(false)
                else if (step === 11) { console.warn("JOIN nsifb report", !!window.feedbackWindow, window.feedbackWindow ? window.feedbackWindow.kind + " | " + window.feedbackWindow.area + " | " + window.feedbackWindow.initialText + " | " + window.feedbackWindow.context.replace(/\n/g, " / ") : ""); if (window.feedbackWindow) window.feedbackWindow.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-nsi-report.png"))) }
                else if (step === 12) { if (window.feedbackWindow) window.feedbackWindow.close(); needCallWindow().networkPopoverForTest() }
                else if (step === 13) { console.warn("JOIN nsifb again prompt", pop.prompt); grab("again"); pop.answerForTest(true) }
                else { console.warn("JOIN nsifb answered prompt", pop.prompt, "report", !!window.feedbackWindow); grab("answered") }
            } else if (step >= 8 && step <= 60 && Qt.application.arguments.indexOf("--join-nsi") >= 0) {
                // --join-nsi: log the network strength each step while loss
                // is applied from outside; capture the bars and popover once
                // it isn't Good.
                console.warn("JOIN nsi", step, callBackend.callNetworkStrength, needCallWindow().nsiShown)
                if (needCallWindow().nsiShown && !needCallWindow().nsiCaptured) {
                    needCallWindow().nsiCaptured = true
                    needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-nsi-tile.png")))
                    needCallWindow().networkPopoverForTest()
                    nsiPopShot.start()
                }
            } else if (step === 9 && Qt.application.arguments.indexOf("--join-compact") >= 0) {
                // --join-compact: minimise the meeting window, capture the
                // compact view (step 12), then restore (step 14).
                needCallWindow().minimizeForTest()
            } else if (step === 12 && Qt.application.arguments.indexOf("--join-compact") >= 0) {
                console.warn("JOIN compact visibility", needCallWindow().visibility, "minimized", needCallWindow().minimizedNow, "shown", needCallWindow().compactViewForTest().visible)
                needCallWindow().compactViewForTest().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-compact.png")))
            } else if (step === 14 && Qt.application.arguments.indexOf("--join-compact") >= 0) {
                needCallWindow().compactViewForTest().restore()
            } else if (step === 15 && Qt.application.arguments.indexOf("--join-compact") >= 0) {
                console.warn("JOIN restored visibility", needCallWindow().visibility, "minimized", needCallWindow().minimizedNow, "compact", needCallWindow().compactViewForTest().visible)
            } else if (step === 10 && Qt.application.arguments.indexOf("--join-leave-all") >= 0) {
                // --join-leave-all: open Leave's menu, capture it, then
                // (step 12) Leave on all my devices.
                needCallWindow().leaveMenuForTest()
            } else if (step === 11 && Qt.application.arguments.indexOf("--join-leave-all") >= 0) {
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-leavemenu.png")))
                console.warn("JOIN leave items", JSON.stringify(needCallWindow().leaveItems))
            } else if (step === 12 && Qt.application.arguments.indexOf("--join-leave-all") >= 0) {
                callBackend.leaveOnAllDevices()
            } else if ((step === 10 || step === 16) && Qt.application.arguments.indexOf("--join-mute-cycle") >= 0) {
                // --join-mute-cycle: unmute, then (step 16) mute again.
                console.warn("JOIN toggle mute, muted", callBackend.callMuted)
                callBackend.toggleMute()
            } else if (step === 16 && Qt.application.arguments.indexOf("--join-camera-off") >= 0) {
                // --join-camera-off: and off again.
                console.warn("JOIN camera off")
                callBackend.toggleCamera()
            } else if (step === 7 && Qt.application.arguments.indexOf("--join-admit") >= 0) {
                // --join-admit: admit the first person waiting in the lobby.
                const lobby = JSON.parse(callBackend.callLobbyJson || "[]")
                console.warn("JOIN admitting", JSON.stringify(lobby))
                // --join-admit-notbot: as if "This isn't a bot" was ticked.
                if (lobby.length) callBackend.admitFromLobby(lobby[0].id, lobby[0].name, Qt.application.arguments.indexOf("--join-admit-notbot") >= 0)
            } else if (step === 10 && Qt.application.arguments.indexOf("--join-react") >= 0) {
                // --join-react: send a Like, capture once it's back (step 12).
                callBackend.sendReaction("like", backend.skinTone)
            } else if (step === 12 && Qt.application.arguments.indexOf("--join-react") >= 0) {
                console.warn("JOIN reactions", JSON.stringify(needCallWindow().reactions))
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-react.png")))
            } else if (step === 7 && Qt.application.arguments.indexOf("--join-mute-all") >= 0) {
                // --join-mute-all: admit each guest waiting (Admit all leaves
                // suspected ones), then (step 10) Mute all.
                JSON.parse(callBackend.callLobbyJson || "[]").forEach(p => callBackend.admitFromLobby(p.id, p.name, false))
            } else if (step === 10 && Qt.application.arguments.indexOf("--join-mute-all") >= 0) {
                console.warn("JOIN before mute all", callBackend.callRosterJson, "can", needCallWindow().canMuteAll)
                needCallWindow().side = "people"
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-muteall-before.png")))
                callBackend.muteAll()
            } else if (step === 11 && Qt.application.arguments.indexOf("--join-mute-all") >= 0) {
                console.warn("JOIN after mute all", callBackend.callRosterJson, "can", needCallWindow().canMuteAll)
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-muteall-after.png")))
            } else if (step >= 7 && step <= 7 + harness.joinStay && Qt.application.arguments.indexOf("--join-mute-test") >= 0) {
                // --join-mute-test (with --join-stay, as organizer): admit
                // whoever waits; once two others are in with their mics on,
                // Mute participant on the first (its tile menu's choice),
                // then 16 s later Mute all; log the roster after each and
                // leave when the time is up.
                JSON.parse(callBackend.callLobbyJson || "[]").forEach(p => callBackend.admitFromLobby(p.id, p.name, false))
                const others = JSON.parse(callBackend.callRosterJson || "[]").filter(p => p.active && p.id !== backend.userMri.toLowerCase() && p.id.indexOf("28:") !== 0)
                const mics = JSON.stringify(others.map(p => [p.name, p.muted, p.server_muted]))
                const t = harness.muteTest
                if (!t.phase && others.length >= 2 && others.every(p => !p.muted)) {
                    console.warn("JOIN mute-test muting", others[0].name, mics)
                    needCallWindow().side = "people"
                    needCallWindow().tileAction("mute", others[0])
                    harness.muteTest = { phase: 1, at: step }
                } else if (t.phase === 1 && step === t.at + 3) {
                    console.warn("JOIN mute-test after mute", mics)
                    needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-muted-one.png")))
                } else if (t.phase === 1 && step === t.at + 8) {
                    console.warn("JOIN mute-test mute all", mics)
                    needCallWindow().muteAll()
                    harness.muteTest = { phase: 2, at: step }
                } else if (t.phase === 2 && step === t.at + 3) {
                    console.warn("JOIN mute-test after mute all", mics)
                    needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-muted-all.png")))
                } else if (step === 7 + harness.joinStay) { console.warn("JOIN mute-test leaving", mics); callBackend.hangUp() }
            } else if (step === 8 + harness.joinStay && Qt.application.arguments.indexOf("--join-mute-test") >= 0) {
                Qt.quit()
            } else if (step >= 7 && step <= 7 + harness.joinStay && Qt.application.arguments.indexOf("--join-deny-wait") >= 0) {
                // --join-deny-wait (with --join-stay): deny the first person
                // who waits in the lobby, then stay until the time is up.
                const lobby = JSON.parse(callBackend.callLobbyJson || "[]")
                if (lobby.length && !harness.deniedOne) { harness.deniedOne = true; console.warn("JOIN deny-wait denying", JSON.stringify(lobby[0])); callBackend.denyFromLobby(lobby[0].id, lobby[0].name) }
                else if (step === 7 + harness.joinStay) { console.warn("JOIN deny-wait leaving"); callBackend.hangUp() }
            } else if (step >= 8 && step <= 40 && Qt.application.arguments.indexOf("--join-controls") >= 0) {
                // --join-controls: Teams' Controls menu and Meeting options
                // dialog (organizers): capture the menu, the dialog at three
                // sections; with --join-controls-toggle, turn "Enable lobby"
                // off and back on through the menu, logging the options.
                const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-controls-" + n + ".png")))
                const opt = n => { var o = needCallWindow().controlsOptions[n]; return o ? o.currentValue : "?" }
                if (step === 8) needCallWindow().runControl("OrganizerControlButton")
                else if (step === 10) { shot("menu"); console.warn("JOIN controls items", JSON.stringify(needCallWindow().controlsItems.map(i => [i.label || i.heading || "-", i.checked, i.enabled]))) }
                else if (step === 11) { needCallWindow().closeMenusForTest(); needCallWindow().openMeetingOptions() }
                else if (step === 13) shot("dialog-access")
                else if (step === 14) needCallWindow().optionsDialogForTest().scrollTo(3)
                else if (step === 15) shot("dialog-participation")
                else if (step === 16) needCallWindow().optionsDialogForTest().scrollTo(5)
                else if (step === 17) shot("dialog-copilot")
                else if (step === 18) needCallWindow().optionsDialogForTest().close()
                // --join-controls-people: the co-organizer picker: capture
                // Roles, remove the co-organizer and Apply, pick them again
                // from the list and Apply, logging what's saved each time.
                else if (Qt.application.arguments.indexOf("--join-controls-people") >= 0 && step >= 19 && step <= 36) {
                    const dlg = needCallWindow().optionsDialogForTest()
                    const picker = () => dlg.pickerForTest("CoOrganizers")
                    const saved = () => JSON.stringify((needCallWindow().controlsOptions.CoOrganizers || {}).selectedPeople)
                    if (step === 19) { needCallWindow().openMeetingOptions() }
                    else if (step === 21) { dlg.scrollTo(1) }
                    else if (step === 22) { shot("roles"); console.warn("JOIN people saved", saved(), "invitees", JSON.stringify(needCallWindow().controlsPeople.invitees), "names", JSON.stringify(needCallWindow().controlsPeople.people), "candidates", JSON.stringify(dlg.candidates("CoOrganizers"))) }
                    else if (step === 23) { picker().unpick(0) }
                    else if (step === 24) { picker().openForTest(); }
                    else if (step === 25) { shot("roles-removed"); console.warn("JOIN people dirty", dlg.dirty, "note", dlg.planningNote) }
                    else if (step === 26) { dlg.tryApply() }
                    else if (step === 29) { console.warn("JOIN people after remove", saved()); picker().typeForTest("OST") }
                    else if (step === 30) { shot("roles-search"); const m = picker().matches; console.warn("JOIN people matches", JSON.stringify(m)); if (m.length) picker().pick(m[0]) }
                    else if (step === 31) { shot("roles-picked") }
                    else if (step === 32) { dlg.tryApply() }
                    else if (step === 35) { console.warn("JOIN people after re-add", saved()); shot("roles-saved") }
                    else if (step === 36) { dlg.close() }
                }
                else if (step === 20 && Qt.application.arguments.indexOf("--join-controls-toggle") >= 0) { console.warn("JOIN controls lobby before", opt("AutoAdmittedUsers")); needCallWindow().pickControl("AutoAdmittedUsers") }
                else if (step === 24) console.warn("JOIN controls lobby after toggle", opt("AutoAdmittedUsers"))
                else if (step === 25 && Qt.application.arguments.indexOf("--join-controls-toggle") >= 0) needCallWindow().pickControl("AutoAdmittedUsers")
                else if (step === 29) console.warn("JOIN controls lobby after second toggle", opt("AutoAdmittedUsers"))
                else if (step === 40) { console.warn("JOIN controls leaving"); callBackend.hangUp() }
            } else if (step === 42 && Qt.application.arguments.indexOf("--join-controls") >= 0) {
                Qt.quit()
            } else if (step >= 3 && step <= 3 + harness.joinStay && Qt.application.arguments.indexOf("--join-retry-watch") >= 0) {
                // --join-retry-watch (with --join-stay): wait while someone
                // in Teams admits, denies or removes us; capture Teams'
                // retry screen when the service ends the call for a reason,
                // then (--join-retry-rejoin) press Rejoin once.
                const reason = callBackend.callEndReason
                if (step % 5 === 3) console.warn("JOIN retry-watch", callBackend.callState, reason)
                if (reason && !harness.retryShotAt) { harness.retryShotAt = step; console.warn("JOIN retry-watch reason", reason, "prejoin", needPreJoin().retryReason, "call", needCallWindow().retryReason) }
                else if (harness.retryShotAt && step === harness.retryShotAt + 2) {
                    const w = needPreJoin().retryReason ? needPreJoin() : needCallWindow()
                    w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-retry-" + reason + ".png")))
                } else if (harness.retryShotAt && step === harness.retryShotAt + 4 && Qt.application.arguments.indexOf("--join-retry-rejoin") >= 0 && !harness.rejoined) {
                    harness.rejoined = true; harness.retryShotAt = 0
                    console.warn("JOIN retry-watch rejoining")
                    if (needPreJoin().retryReason) { needPreJoin().retryReason = ""; needPreJoin().rejoin() } else { needCallWindow().retryReason = ""; needCallWindow().rejoin() }
                } else if (step === 3 + harness.joinStay) { console.warn("JOIN retry-watch leaving"); callBackend.hangUp(); Qt.callLater(Qt.quit) }
            } else if (step >= 7 && step <= 7 + harness.joinStay && Qt.application.arguments.indexOf("--join-admit-remove") >= 0) {
                // --join-admit-remove (with --join-stay): admit the first
                // person who waits in the lobby, remove them from the
                // meeting 16 s later, then stay until the time is up.
                const lobby = JSON.parse(callBackend.callLobbyJson || "[]")
                if (lobby.length && !harness.admitted) { harness.admitted = { id: lobby[0].id, name: lobby[0].name, at: step }; console.warn("JOIN admit-remove admitting", lobby[0].name); callBackend.admitFromLobby(lobby[0].id, lobby[0].name, false) }
                else if (harness.admitted && step === harness.admitted.at + 8) { console.warn("JOIN admit-remove removing", harness.admitted.name); callBackend.denyFromLobby(harness.admitted.id, harness.admitted.name) }
                else if (step === 7 + harness.joinStay) { console.warn("JOIN admit-remove leaving"); callBackend.hangUp() }
            } else if (step === 8 + harness.joinStay && (Qt.application.arguments.indexOf("--join-admit-remove") >= 0 || Qt.application.arguments.indexOf("--join-deny-wait") >= 0)) {
                Qt.quit()
            } else if (step === 8 + harness.joinStay && Qt.application.arguments.indexOf("--join-deny-wait") >= 0) {
                Qt.quit()
            } else if (step === 7 && Qt.application.arguments.indexOf("--join-deny") >= 0) {
                // --join-deny: deny the last person waiting in the lobby.
                const lobby = JSON.parse(callBackend.callLobbyJson || "[]")
                console.warn("JOIN denying", JSON.stringify(lobby))
                if (lobby.length) callBackend.denyFromLobby(lobby[lobby.length - 1].id, lobby[lobby.length - 1].name)
            } else if (harness.joinRaise && step === 8) {
                // --join-raise: raise your hand, then lower it.
                callBackend.toggleHand()
            } else if (harness.joinRaise && step === 11) {
                console.warn("JOIN hand raised", callBackend.callHandRaised, "hands", needCallWindow().hands.length, "status", backend.statusText)
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-raised.png")))
            } else if (harness.joinRaise && step === 16 && Qt.application.arguments.indexOf("--join-raise-hold") < 0) {
                // (--join-raise-hold: keep it up until the end.)
                callBackend.toggleHand()
            } else if (harness.joinRaise && step === 19) {
                console.warn("JOIN hand lowered", !callBackend.callHandRaised, "hands", needCallWindow().hands.length, "status", backend.statusText)
            } else if (step === 12 + harness.joinStay) {
                console.warn("JOIN state", callBackend.callState, "audio", callBackend.callHasAudio, "muted", callBackend.callMuted, "window muted", needCallWindow().muted, "hasAudio", needCallWindow().hasAudio, "roster", callBackend.callRosterJson.length, "status", backend.statusText)
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-meeting.png")))
                needCallWindow().side = "people"
            } else if (step === 13 + harness.joinStay) {
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-people.png")))
                // --join-end: open Leave's menu (captured next), then End meeting.
                if (Qt.application.arguments.indexOf("--join-end") >= 0) needCallWindow().leaveMenuForTest()
                // --join-invite: open Share invite (captured next).
                if (Qt.application.arguments.indexOf("--join-invite") >= 0) needCallWindow().inviteForTest()
                // --join-audio-options: open the Mic options (captured next).
                if (Qt.application.arguments.indexOf("--join-audio-options") >= 0) needCallWindow().audioOptionsForTest()
            } else if (step === 14 + harness.joinStay && Qt.application.arguments.indexOf("--join-invite") >= 0) {
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-invite.png")))
            } else if (step === 15 + harness.joinStay && Qt.application.arguments.indexOf("--join-invite") >= 0) {
                callBackend.hangUp()
            } else if (step === 14 + harness.joinStay && Qt.application.arguments.indexOf("--join-audio-options") >= 0) {
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-audio.png")))
            } else if (step === 15 + harness.joinStay && Qt.application.arguments.indexOf("--join-audio-options") >= 0) {
                callBackend.hangUp()
            } else if (step === 14 + harness.joinStay) {
                if (Qt.application.arguments.indexOf("--join-end") >= 0) {
                    needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-leavemenu.png")))
                    callBackend.endMeeting()
                } else callBackend.hangUp()
            }
            else if (step === 16 + harness.joinStay && !Qt.application.arguments.some(a => a.startsWith("--cqf-test"))) { Qt.quit() }
            step++
        }
    }
    ]
}
