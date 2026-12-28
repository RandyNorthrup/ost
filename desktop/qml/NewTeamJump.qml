// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A team just made (Create team) or joined (Join a team) opens once the
// team list has it (TASK-0962): found by its thread or group id only, as
// every answer to a create or a join names it (Teams takes a create's
// answer without them for a failure), and only while the reloads asked for
// here last (`maxTries`, `every` ms apart). Then, or when another account
// signs in, the wait is over. (Before, a team that didn't come stayed
// waited for: a reload that brings the list as it was signals nothing, so
// no try followed or ended the wait, and any later change of the list with
// that team, or with one of the same name, opened it and its Add members.
// Main.qml; desktop/tests/tst_new_team_jump.qml.)
QtObject {
    id: root
    // chatBackend: teamsJson, reloadTeams(), accountGone()
    required property var chats
    // The team waited for: {group, thread, made}.
    property var pending: null
    property int tries: 0
    readonly property int maxTries: 6
    property int every: 3000
    // The team is in the list: `team`, its row there. `made`: by you just
    // now (Teams offers Add members then), not joined.
    signal ready(var team, bool made)

    function wait(groupId, threadId, made) {
        root.drop()
        root.chats.reloadTeams()
        if (!groupId && !threadId) return
        root.pending = { group: groupId || "", thread: threadId || "", made: !!made }
        root.tries = 1
        root.retry.restart()
        // (It may be there already: then no reload changes the list.)
        root.look()
    }
    function drop() { root.pending = null; root.retry.stop() }

    function look() {
        const p = root.pending
        if (!p) return
        const t = JSON.parse(root.chats.teamsJson || "[]").find(t => (p.thread && t.thread_id === p.thread) || (p.group && t.id === p.group))
        if (!t) return
        root.drop()
        root.ready(t, p.made)
    }

    property Timer retry: Timer {
        interval: root.every
        repeat: true
        onTriggered: {
            if (root.tries >= root.maxTries) { root.drop(); return }
            root.tries++
            root.chats.reloadTeams()
        }
    }
    property Connections lists: Connections {
        target: root.chats
        function onTeamsJsonChanged() { root.look() }
        function onAccountGone() { root.drop() }
    }
}
