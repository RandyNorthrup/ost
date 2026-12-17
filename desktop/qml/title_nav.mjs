// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The title bar's history and slash commands, as Teams 26304 keeps and
// lists them (TitleBar.qml, Main.qml). `node --test desktop/tests/`.

/// Teams' window history depth (core maxWindowHistoryLength).
export const HISTORY_MAX = 10;

/// Two places are the same place: the same app, and in Chat the same
/// chat or channel and tab, in Settings the same page.
export function samePlace(a, b) {
    return !!a && !!b && a.view === b.view
        && (a.view !== "chat" || (a.chatId === b.chatId && (a.tab || "") === (b.tab || "")))
        && (a.view !== "settings" || a.page === b.page);
}

/// Visiting `place`: {stack, index} after it, as Teams' window history
/// pushes (the places after the current one go; at most `max` are kept,
/// the oldest dropped; the current place again changes nothing).
export function visit(stack, index, place, max = HISTORY_MAX) {
    const top = index >= 0 ? stack[index] : null;
    if (samePlace(top, place)) return { stack: stack, index: index };
    // An app still opening (Chat before its chat, Settings before its page)
    // becomes the place it opens: one entry, as Teams keeps.
    const opening = !!top && top.view === place.view
        && ((top.view === "chat" && !top.chatId) || (top.view === "settings" && !top.page));
    const keep = opening ? index : index + 1;
    const next = stack.slice(0, keep).concat([place]).slice(-max);
    return { stack: next, index: next.length - 1 };
}

/// The places Back's and Forward's menus list, nearest first, each with
/// its index in the stack.
export function backPlaces(stack, index) {
    return stack.slice(0, Math.max(0, index)).map((p, i) => ({ place: p, index: i })).reverse();
}
export function forwardPlaces(stack, index) {
    return stack.slice(index + 1).map((p, i) => ({ place: p, index: index + 1 + i }));
}

/// Teams' powerbar commands, in its order (26304): name and, for the
/// status ones, the availability they set.
export const SLASH_COMMANDS = Object.freeze([
    { name: "goto" }, { name: "available", status: "Available" }, { name: "chat" }, { name: "call" },
    { name: "away", status: "Away" }, { name: "busy", status: "Busy" }, { name: "dnd", status: "DoNotDisturb" },
    { name: "brb", status: "BeRightBack" }, { name: "offline", status: "Offline" },
]);

/// What "/<typed>" lists: the commands, then the apps, whose name the
/// typed text starts (any case; all of them for "/" alone).
export function slashMatches(text, commands, apps) {
    const q = String(text || "").replace(/^\//, "").trim().toLowerCase();
    const fits = c => !q || String(c.name).toLowerCase().startsWith(q);
    return commands.concat(apps || []).filter(fits);
}
