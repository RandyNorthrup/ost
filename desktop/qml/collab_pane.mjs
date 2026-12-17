// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Some channels use a legacy suffix that does not identify a channel on its own.
export function isChannelConversation(id, listedChannel) {
    return id.endsWith("@thread.tacv2") || (listedChannel && id.endsWith("@thread.skype"));
}

export function paneForConversation(id, listedChannel) {
    return isChannelConversation(id, listedChannel) ? "teams" : "chats";
}
