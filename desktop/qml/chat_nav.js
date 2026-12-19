// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

.pragma library
// The chat list's keyboard rows (ChatList.qml navItems), as plain
// functions: a QML binding this size made qmlcachegen's ahead-of-time
// compiler run past 2 GB on ChatList.qml (TASK-0599), and
// desktop/tests/chat_nav.test.mjs runs it under Node.
//
// rows(s): the rows the keyboard goes through, in order, as Teams' tree
// lists them (Copilot, the section headers at level 1, their rows at level
// 2, a team's channels at level 3): {id, cid (a conversation's id), kind,
// label, level, parent, branch, open, …}. `s` holds what it needs:
// {showCopilot, pane, personal, hasRequests, filtered, sections,
// teamsFolded, labels, sectionKey(f), folderTitle(f), teamOpen(t)}.

/// A channel row's id: its own under its team, "{id}@{section}" in a section
/// (where it is listed too).
function channelNavId(id, sectionKey) { return sectionKey ? id + "@" + sectionKey : id }

function rows(s) {
    const L = s.labels
    const out = []
    if (s.showCopilot && s.pane !== "teams") out.push({ id: "copilot", kind: "copilot", label: L.copilot, level: 1 })
    if (s.personal && s.hasRequests && !s.filtered) out.push({ id: "requests", kind: "requests", label: L.requests, level: 1 })
    for (const sec of s.sections) {
        const key = s.sectionKey(sec.folder)
        const sid = "sec:" + key
        out.push({ id: sid, kind: "section", label: s.folderTitle(sec.folder), folder: sec.folder, level: 1, branch: true, open: sec.folder.expanded })
        if (!sec.folder.expanded) continue
        for (const r of sec.rows) {
            if (r.type === "chat" && r.chat) out.push({ id: r.chat.id, cid: r.chat.id, kind: "chat", label: r.chat.name || "", chat: r.chat, folder: sec.folder, parent: sid, level: 2 })
            // (A channel in a section is also listed under its team: the
            // section's row has an id of its own; a flat row is the only one.)
            else if (r.type === "channel" && r.channel) out.push({ id: r.flat ? r.channel.id : channelNavId(r.channel.id, key), cid: r.channel.id, kind: "channel", label: r.channel.name || "", channel: r.channel, team: r.team, folder: sec.folder, parent: sid, level: 2 })
            else if (r.type === "slice") out.push({ id: "slice:" + r.key, kind: "slice", label: r.label, slice: r.key, parent: sid, level: 2 })
            else if (r.type === "team" && r.team) {
                const tid = "team:" + r.team.id
                const open = s.teamOpen(r.team) && !s.teamsFolded
                out.push({ id: tid, kind: "team", label: r.team.name || "", team: r.team, folder: sec.folder, parent: sid, level: 2, branch: true, open: open })
                if (open) for (const ch of r.team.channels) out.push({ id: ch.id, cid: ch.id, kind: "channel", label: ch.name || "", channel: ch, team: r.team, parent: tid, level: 3 })
                // Teams' See all channels, under a team with hidden channels.
                if (open && r.team.someHidden === true && !s.filtered) out.push({ id: "seeAllChannels:" + r.team.id, kind: "seeAllChannels", label: L.seeAllChannels, team: r.team, parent: tid, level: 3 })
            }
            // See more takes the keyboard too (Enter / Space shows more).
            else if (r.type === "seeMore") out.push({ id: "seeMore:" + r.kind, kind: "seeMore", label: L.seeMore, seeMore: r.kind, parent: sid, level: 2 })
            else if (r.type === "community" && r.community) out.push({ id: r.community.id, kind: "community", label: r.community.name || "", community: r.community, parent: sid, level: 2 })
            else if (r.type === "seeAllTeams") out.push({ id: "seeAllTeams", kind: "seeAllTeams", label: L.seeAllTeams, parent: sid, level: 2 })
            else if (r.type === "joinCommunities") out.push({ id: "joinCommunities", kind: "joinCommunities", label: L.joinCommunities, parent: sid, level: 2 })
            else if (r.type === "newMessage") out.push({ id: "newMessage", kind: "newMessage", label: L.newMessage, parent: sid, level: 2 })
        }
    }
    return out
}
