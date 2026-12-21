// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

/// A Teams meeting's chat thread from its join link
/// (https://teams.microsoft.com/l/meetup-join/<thread>/<message>?…):
/// "19:…@thread.v2" (or a channel's @thread.tacv2 / @thread.skype), or ""
/// when the link names none. The page beside Activity reads the meeting's
/// tabs (Shared, Recap, Meeting Whiteboard, Q&A, added ones) from it
/// (TASK-0863).
export function joinThread(url) {
    const m = /\/meetup-join\/([^/?#]+)/.exec(String(url || ""));
    if (!m) return "";
    let t;
    try { t = decodeURIComponent(m[1]); } catch (e) { return ""; }
    return /^19:[^\s/@]+@thread\.(v2|tacv2|skype)$/.test(t) ? t : "";
}
