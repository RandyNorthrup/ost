// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// SignIn.qml's rule for the sign-in page's navigations (TASK-0464).
// Tested by desktop/tests/sign_in_nav.test.mjs.
//
// - Only the page itself (the main frame) answers the sign-in: a frame
//   inside it going to the return address is refused and never handed to
//   the sign-in, so it can't use up the pending sign-in.
// - Anything but https (and about:blank) is refused, in any frame.

function webOrBlank(url) {
    return url.indexOf("https://") === 0 || url === "about:blank";
}

/// "reject" or "load" for a navigation to `url`. `isReturn(url)`: the
/// sign-in's return address; `answer(url)`: hand the page's navigation to
/// the sign-in (true when it was the answer and the view must stop).
export function navigation(url, mainFrame, isReturn, answer) {
    if (!mainFrame) {
        return isReturn(url) || !webOrBlank(url) ? "reject" : "load";
    }
    if (answer(url)) {
        return "reject";
    }
    return webOrBlank(url) ? "load" : "reject";
}
