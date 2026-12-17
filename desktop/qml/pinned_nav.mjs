// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Web views kept on one site (TASK-0483): the video filter app's host and
// the recap and event recording players. The page itself (the main frame)
// stays on the origin it was opened at; its frames may load https (and
// about:, blob:, data:) pages. Tested by desktop/tests/pinned_nav.test.mjs.

/// The https origin of `url` ("" for anything else).
export function originOf(url) {
    try {
        const u = new URL(String(url));
        return u.protocol === "https:" ? u.origin : "";
    } catch (e) {
        return "";
    }
}

/// "load" or "reject" for a navigation to `url` in a view pinned to
/// `origin` (the https origin it was opened at).
export function navigation(url, mainFrame, origin) {
    url = String(url);
    if (!mainFrame) {
        return /^(https:|about:|blob:|data:)/.test(url) ? "load" : "reject";
    }
    if (url === "about:blank") {
        return "load";
    }
    return origin && originOf(url) === origin ? "load" : "reject";
}
