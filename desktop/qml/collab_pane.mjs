// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Some channels use a legacy suffix that does not identify a channel on its own.
export function isChannelConversation(id, listedChannel) {
    return id.endsWith("@thread.tacv2") || (listedChannel && id.endsWith("@thread.skype"));
}

function parsedList(json) {
    try { return JSON.parse(json || "[]"); } catch (e) { return []; }
}

// The same, where only the teams list (chatBackend.teamsJson) is at hand: a
// legacy id is a channel's when the list names it among its channels.
export function isChannelIn(id, teamsJson) {
    if (id.endsWith("@thread.tacv2")) return true;
    if (!id.endsWith("@thread.skype")) return false;
    const teams = parsedList(teamsJson);
    return teams.some(t => (t.channels || []).some(c => c.id === id));
}

export function paneForConversation(id, listedChannel) {
    return isChannelConversation(id, listedChannel) ? "teams" : "chats";
}
