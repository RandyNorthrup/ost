// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A channel's Files tab (ChannelFiles.qml) shows filesBackend.channelFilesJson
// only when it answers this tab (review H7c): a load names its channel; a
// change (rename, delete, …) names the folder it reloaded, which must be
// the folder open here. A late answer for the channel or folder left
// before is not shown.

/// Whether `reply` (channelFilesJson, parsed) is for channel `channelId`
/// with folder `here` ({drive_id, id}, or null) open.
export function replyIsHere(reply, channelId, here) {
    const r = reply || {};
    if (r.channel) return r.channel === channelId;
    return !!here && !!r.item_id && r.drive_id === here.drive_id && r.item_id === here.id;
}
