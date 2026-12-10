// Graph also returns channel IDs ending in @thread.skype, a suffix
// that does not by itself identify a channel. Trust the channel list.
export function isChannelConversation(id, listedChannel) {
    return listedChannel || id.endsWith("@thread.tacv2");
}

export function paneForConversation(id, listedChannel) {
    return isChannelConversation(id, listedChannel) ? "teams" : "chats";
}
