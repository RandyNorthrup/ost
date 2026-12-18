// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --team-live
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

    // --team-live=<action> with --shots=<dir>: live team actions, only on
    // teams named "OST TEST…" and only adding OST Test 2 or "OST Guest…":
    // create:<name> (Create team from scratch, public), join:<name> (Join a
    // team: search it, Join), add:<team>:<person> (Add member), delete:<team>
    // (Delete, the checkbox ticked). TEAMLIVE lines; teamlive-*.png.
    Timer {
        readonly property string spec: (Qt.application.arguments.find(a => a.startsWith("--team-live=")) || "").slice(12)
        running: spec.length > 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const dir = ((Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp/act").slice(8)) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "teamlive-" + n + ".png"))
            const log = (...a) => console.warn("TEAMLIVE", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const parts = spec.split(":"), action = parts[0], name = parts[1] || "", who = parts[2] || ""
            const team = () => JSON.parse(chatBackend.teamsJson || "[]").find(t => t.name === name)
            if (!name.startsWith("OST TEST") || (action === "add" && who !== "OST Test 2" && !who.startsWith("OST Guest"))) { log("refused", spec); Qt.quit(); return }
            if (action === "create") {
                if (st === 0) { rail.current = "chat"; needCreateTeamDialog().startScratch(false) }
                else if (st === 1) {
                    needCreateTeamDialog().setNameForTest(name); needCreateTeamDialog().isPublic = true; needCreateTeamDialog().setFirstChannelForTest("OST TEST channel")
                    // --team-live-agent: Add Channel Agent ticked.
                    if (Qt.application.arguments.indexOf("--team-live-agent") >= 0) log("agent box", JSON.stringify(needCreateTeamDialog().setAgentForTest(true)))
                }
                else if (st === 2) { shot("create-form"); log("body", JSON.stringify(needCreateTeamDialog().bodyForTest())); needCreateTeamDialog().create() }
                else if (st === 4) { log("agent toast", JSON.stringify(channelAgentToast.stateForTest())); shot("agent-progress") }
                else if (st === 8) { const t = team(); log("created", t ? t.thread_id : "not listed yet", "open", chatBackend.currentChatName, chatBackend.currentChatId); shot("created") }
                else if (st === 12) { const t = team(); log("listed", !!t, t ? JSON.stringify(t.channels.map(c => c.name)) : "", "add members open", newTeamMembers.opened, "open", chatBackend.currentChatName); shot("created-later"); newTeamMembers.close() }
                // With --team-live-agent: the toasts until the agent's welcome
                // is in the channel (Teams waits up to 600 s).
                else if (st === 13) { if (Qt.application.arguments.indexOf("--team-live-agent") < 0) Qt.quit() }
                else if (st > 13) {
                    const a = channelAgentToast.stateForTest()
                    if (st % 5 === 0) log("agent toast", JSON.stringify(a))
                    if (a.state === "done" || a.state === "error" || a.state === "" || st > 230) { log("agent end", JSON.stringify(a)); shot("agent-" + (a.state || "gone")); step = 1000 }
                    if (st >= 1000) Qt.quit()
                }
            } else if (action === "join") {
                if (st === 0) { rail.current = "chat"; window.openTeamPage("join") }
                else if (st === 2) needJoinTeamPage().searchForTest(name)
                else if (st === 5) { log("found", JSON.stringify(needJoinTeamPage().results.map(t => [t.name, t.private]))); shot("join-search"); const t = needJoinTeamPage().results.find(t => t.name === name); if (t) needJoinTeamPage().join(t) }
                else if (st === 9) { log("state", JSON.stringify(needJoinTeamPage().joinState), "listed", !!team(), "open", chatBackend.currentChatName); shot("joined") }
                else if (st === 12) { log("listed later", !!team()); Qt.quit() }
            } else if (action === "add") {
                const am = chatList.teamMenuForTest().addMembersForTest()
                if (st === 0) { const t = team(); if (!t) { log("no team"); Qt.quit(); return } chatList.teamMenuForTest().team = t; am.start(t.id, t.thread_id, t.name) }
                else if (st === 2) am.searchForTest(who)
                else if (st === 5) { const r = am.results; log("results", JSON.stringify(r.map(x => x.name))); const p = r.find(x => x.name === who); if (p) am.pick(p); shot("add-picked") }
                else if (st === 6) { am.add() }
                else if (st === 10) { log("outcome", JSON.stringify(am.outcome)); shot("add-done") }
                else if (st === 11) { am.close(); Qt.quit() }
            } else if (action === "delete") {
                if (st === 0) { const t = team(); if (!t) { log("no team"); Qt.quit(); return } chatList.openTeamMenu(t, chatList, 120, 300) }
                else if (st === 1) { shot("delete-menu"); chatList.teamMenuForTest().menu.close(); chatList.teamMenuForTest().teamActionForTest().start("delete", name) }
                else if (st === 2) { chatList.teamMenuForTest().teamActionForTest().checked = true; shot("delete-dialog") }
                else if (st === 3) { const d = chatList.teamMenuForTest().teamActionForTest(); d.confirmed(true); d.close() }
                else if (st === 9) { log("still listed", !!team()); shot("deleted"); Qt.quit() }
            }
        }
    }
    ]
}
