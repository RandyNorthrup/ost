// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-share-test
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

    // --channel-share-test=<ops> (TASK-0087), one op every 6 s on
    // --share-team=<team name> (default OST Test Team), each logged as a
    // CHSHARE line with the backend's answer: create:<type>:<name> (Private
    // or Shared, through Create a channel's own request), members:<channel
    // name>:<person mri> (Teams' addChannelMembers), invite:<channel name>:
    // <owner mri> (Share with a team), own:<channel name>:<team name> (Share
    // with a team you own), sharedwith:<channel name>, invites (your Pending
    // invites), accept:<invitation id>:<team name>, decline:<invitation
    // id>, delete:<channel name>. Quits when done unless --share-stay.
    Timer {
        readonly property var ops: (Qt.application.arguments.find(a => a.startsWith("--channel-share-test=")) || "").slice(21).split(",").filter(s => s.length)
        running: ops.length > 0 && backend.signedIn && !!chatBackend.teamsJson
        interval: 6000; repeat: true
        property int idx: 0
        property string lastOp: ""
        readonly property string teamName: (Qt.application.arguments.find(a => a.startsWith("--share-team=")) || "--share-team=OST Test Team").slice(13)
        function team(n) { return (JSON.parse(chatBackend.teamsJson || "[]")).find(t => t.name === (n || teamName)) }
        function channel(n) { const t = team(); return t ? (t.channels || []).find(c => c.name === n) : null }
        onTriggered: {
            if (idx >= ops.length) { if (Qt.application.arguments.indexOf("--share-stay") < 0) Qt.quit(); stop(); return }
            const op = ops[idx++]
            const p = op.split(":")
            // createteam:<name> (a private team from scratch, you its owner),
            // deleteteam:<name>.
            if (p[0] === "createteam") { chatBackend.channelAction("create-team", "", "", JSON.stringify({ mode: "scratch", name: p.slice(1).join(":"), description: "", "public": false, firstChannel: "" })); console.warn("CHSHARE", op); return }
            if (p[0] === "deleteteam") { const d = team(p.slice(1).join(":")); if (d) chatBackend.channelAction("team-delete", d.id, d.thread_id, ""); console.warn("CHSHARE", op, d ? d.id : "(no team)"); return }
            const t = team()
            if (!t) { console.warn("CHSHARE no team", teamName); return }
            const ch = p.length > 1 ? channel(p[1]) : null
            lastOp = p[0]
            if (p[0] === "create") {
                const general = (t.channels || []).find(c => c.general)
                chatBackend.channelAction("create-channel", t.id, general ? general.id : "", JSON.stringify({ name: p.slice(2).join(":"), description: "", type: p[1], layout: "Conversational", recommend: false }))
            } else if (p[0] === "members" && ch) chatBackend.channelAction("channel-add-members", t.id, t.thread_id, JSON.stringify({ channel: ch.id, users: [{ mri: p.slice(2).join(":"), owner: false }] }))
            else if (p[0] === "invite" && ch) chatBackend.channelAction("share-team-owner", t.id, ch.id, JSON.stringify({ users: [p.slice(2).join(":")] }))
            else if (p[0] === "own" && ch) { const o = team(p[2]); chatBackend.channelAction("share-own-team", t.id, ch.id, JSON.stringify({ team: o ? o.id : "", thread: o ? o.thread_id : "" })) }
            else if (p[0] === "sharedwith" && ch) chatBackend.channelAction("shared-with", t.id, ch.id, "")
            // answer:<channel>:<invitation id>:<approve|deny|remove> (the host's side).
            else if (p[0] === "answer" && ch) chatBackend.channelAction("channel-invitation", t.id, ch.id, JSON.stringify({ id: p[2], action: p[3] }))
            // manage:<channel>: Manage channel on it (members, invites), with pictures.
            else if (p[0] === "manage" && ch) { window.openManageChannel(ch.id); Qt.callLater(() => window.contentItem.grabToImage(g => g.saveToFile(window.shotPath.replace(".png", "-share-manage.png")))) }
            else if (p[0] === "shot") window.contentItem.grabToImage(g => g.saveToFile(window.shotPath.replace(".png", "-share-" + (p[1] || "x") + ".png")))
            else if (p[0] === "mtab") needManageChannel().tab = p[1]
            else if (p[0] === "invites") chatBackend.channelAction("invitations", "", "", "")
            else if (p[0] === "accept") { const o = team(p[2]); chatBackend.channelAction("invitation-answer", "", "", JSON.stringify({ id: p[1], thread: o ? o.thread_id : "" })) }
            else if (p[0] === "decline") chatBackend.channelAction("invitation-answer", "", "", JSON.stringify({ id: p[1] }))
            else if (p[0] === "delete" && ch) chatBackend.channelAction("delete-channel", t.id, ch.id, "")
            else console.warn("CHSHARE skipped", op, ch ? "" : "(no channel)")
            console.warn("CHSHARE", op)
        }
    },

    Connections {
        target: chatBackend
        enabled: Qt.application.arguments.some(a => a.startsWith("--channel-share-test="))
        function onChannelActionResultChanged() { console.warn("CHSHARE result", chatBackend.channelActionResult.slice(0, 6000)) }
    }
    ]
}
