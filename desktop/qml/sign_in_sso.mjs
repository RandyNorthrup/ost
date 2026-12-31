// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The sign-in page and the identity broker (TASK-0773): Microsoft's page is
// shown once the broker has been looked for, so its first request carries
// the device's sign-in when there is one, or when `timer` (3 s) fires,
// whichever comes first. `show` must be safe to call more than once.
// Returns "now" or "waiting". The harness's --sso-wait-test runs this with
// the real WebSso object, so a renamed member fails there, not on a user's
// sign-in screen.
export function whenLookedUp(sso, show, timer) {
    if (!sso || sso.lookedUp) {
        show()
        return "now"
    }
    sso.lookedUpChanged.connect(show)
    timer.triggered.connect(show)
    timer.start()
    return "waiting"
}

// Whether the page at `address` waits before it loads (issue #402): it is a
// SharePoint page (or an app's address with SharePoint's placeholders, as
// Lists' `https://{teamSiteDomain}{teamSitePath}/...`), and OST is just
// signing the web pages in to SharePoint. Loaded before that, it would go to
// Microsoft's sign-in and stay there. `sso.sharePointPending` ends by itself
// within 10 s (src/web_sso.rs); ask again when it changes.
export function waitsForSharePoint(sso, address) {
    return !!sso && sso.sharePointPending === true && /\.sharepoint\.com\b|\{(team|my)Site/i.test(String(address || ""))
}
