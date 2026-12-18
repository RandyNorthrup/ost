// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --embedded-apps-test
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

    // --embedded-apps-test[=<list>]: Teams' embedded first-party apps as OST
    // hosts them (TASK-0038, docs/spec/app-host.md), one after another, about
    // 40 s each: whiteboard, shifts, clipchamp (the app bar's personal apps),
    // copilot (the chat list's row), office (ost-open-test.docx from My
    // files with the "Teams" choice, the device setting put back after),
    // settings (Files and links), sto (Share to Outlook on your newest
    // message in --embed-chat, default the test group chat; closed without
    // sending, which discards the draft) and ir (Immersive Reader on the
    // newest message). EMBED lines: each app's host events (TeamsJS
    // initialize, appLoaded, success, failure…) or the dialog's state;
    // pictures embed-<item>.png. Quits unless --embed-stay.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--embedded-apps-test")) && backend.signedIn && chatList.chats.length > 1
        interval: 5000; repeat: true
        property var items: ((Qt.application.arguments.find(a => a.startsWith("--embedded-apps-test=")) || "").slice(21) || "whiteboard,shifts,clipchamp,copilot,settings,office,sto,ir").split(",")
        property int idx: 0
        property int tick: 0
        property string before: ""
        readonly property string chatId: (Qt.application.arguments.find(a => a.startsWith("--embed-chat=")) || "").slice(13) || harness.testGroupChatId()
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-embed-" + tag + ".png")))
            const item = items[idx]
            const next = () => { idx++; tick = -1; if (idx >= items.length && Qt.application.arguments.indexOf("--embed-stay") < 0) Qt.quit() }
            if (idx >= items.length) return
            const hosted = ["whiteboard", "planner", "onenote", "clipchamp", "shifts"].indexOf(item)
            // --embed-message=<text>: the newest message with that text (a
            // card's message for the reader's card text), else your newest.
            const want = (Qt.application.arguments.find(a => a.startsWith("--embed-message=")) || "").slice(16)
            const newest = () => { var ms = conversation.messageHostForTest().messages || []; for (var i = ms.length - 1; i >= 0; i--) if (ms[i].id && !ms[i].deleted && (want ? (ms[i].text || "").indexOf(want) >= 0 : ms[i].mine)) return ms[i]; return null }
            if (hosted >= 0) {
                if (tick === 0) rail.openApp(item)
                else if (tick === 8) {
                    const v = window.hostedAppView(item)
                    console.warn("EMBED", item, JSON.stringify({ events: v ? v.hostEvents : null, header: v ? v.headerShown : null, tab: v && v.personalTab ? v.personalTab.entity_id : "" }))
                    cap(item); next()
                }
            } else if (item === "copilot") {
                if (tick === 0) { rail.current = "chat"; chatList.openCopilot() }
                else if (tick === 9) { const v = copilotView.item; console.warn("EMBED copilot", JSON.stringify({ events: v ? v.hostEvents : null })); cap(item); next() }
            } else if (item === "settings") {
                if (tick === 0) { rail.current = "settings"; needSettings().pageForTest("files") }
                else if (tick === 1) { cap(item); next() }
            } else if (item === "office") {
                const f = (needOneDrive().driveData.items || []).find(i => i.name === "ost-open-test.docx")
                if (tick === 0) { before = settingsBackend.setting("fileOpenIn"); settingsBackend.setSetting("fileOpenIn", "teams"); rail.current = "onedrive"; needOneDrive().open("myfiles") }
                else if (tick === 2) { console.warn("EMBED office file", !!f); if (f) filesBackend.openFile(f.web_url, f.name, JSON.stringify(f)) }
                else if (tick === 10) {
                    const v = officeView.item
                    console.warn("EMBED office", JSON.stringify({ rail: rail.current, app: window.officeFile ? window.officeFile.appName : "", events: v ? v.hostEvents : null, frame: v ? JSON.parse(v.hostStateForTest()).params : null }))
                    cap(item); settingsBackend.setSetting("fileOpenIn", before); next()
                }
            } else if (item === "sto" || item === "ir") {
                if (tick === 0) {
                    rail.current = "chat"; chatList.copilotOpen = false
                    // (A channel, such as a Threads-layout one, too.)
                    const teams = chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []
                    const c = chatList.chats.find(c => c.id === chatId) || teams.reduce((a, t) => a.concat(t.channels || []), []).find(c => c.id === chatId)
                    if (c) chatBackend.selectChat(c.id, c.name)
                }
                else if (tick === 3) {
                    const m = newest(); const h = conversation.messageHostForTest()
                    console.warn("EMBED", item, "message", !!m, m && item === "ir" ? JSON.stringify({ cards: (m.cards || []).length, reader: (m.reader_html || "").slice(0, 400) }) : "")
                    if (m && item === "sto") h.shareToOutlookNow().start(m)
                    else if (m) h.openImmersiveReader(m)
                } else if (tick === 9) {
                    const h = conversation.messageHostForTest()
                    if (item === "sto") {
                        const d = h.shareToOutlookNow().dialog
                        console.warn("EMBED sto", JSON.stringify({ request: h.shareToOutlookNow().lastRequest, events: h.shareToOutlookNow().events, dialog: d ? JSON.parse(d.stateForTest()).events : null }))
                    } else console.warn("EMBED ir", h.immersiveReaderNow().stateForTest())
                    cap(item)
                } else if (tick === 10) {
                    const h = conversation.messageHostForTest()
                    if (item === "sto") h.shareToOutlookNow().close(); else h.immersiveReaderNow().close()
                } else if (tick === 12) {
                    const h = conversation.messageHostForTest()
                    console.warn("EMBED", item, "closed", item === "sto" ? JSON.stringify(h.shareToOutlookNow().events) : h.immersiveReaderNow().opened)
                    next()
                }
            } else next()
            tick++
        }
    }
    ]
}
