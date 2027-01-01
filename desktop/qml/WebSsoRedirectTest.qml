// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtWebEngine

// --websso-redirect-test (test-harness builds; TASK-0773, Codex P1): the
// identity broker's credential (its PRT SSO cookie) reaches
// https://login.microsoftonline.com and nothing else, redirects included;
// a new account's replaces it; signing out takes it out; it leaves the
// store a few seconds after the sign-in request it was set for, and at its
// lifetime; and it never goes into Qt's default profile, which other web
// views fall back to. SharePoint's cookie (issue #402) the same way: it
// reaches its own host over https only, a new one replaces it, signing out
// takes it out, and an answer that comes after a sign-out isn't set; and a
// recording's player on SharePoint (PinnedPlayerWeb.qml) isn't asked for
// before its cookie is in, and then with it. The real
// sign-in plugin, with stand-in credentials (WebSso.harnessRedirectCredential,
// harnessSiteCookie),
// on a profile of its own; the pages come through
// src/websso_redirect_test.rs's local proxy, which keeps the real host
// names. Each page is loaded in turn, then what the servers saw is judged.
// Logs WEBSSOREDIRECT lines, then quits.
Item {
    id: t
    required property var sso
    /// The app's theme, which a web view's dialogs take.
    required property var th
    width: 640
    height: 480
    readonly property string first: "ost-harness-stand-in-credential"
    readonly property string second: "ost-harness-second-account-credential"
    readonly property string siteHost: "contoso.sharepoint.com"
    readonly property string siteFirst: "ost-harness-stand-in-site-cookie"
    readonly property string siteSecond: "ost-harness-second-site-cookie"
    // Each step: the page, the view that loads it, the credential set
    // first (undefined: as it is; "": taken out, as signing out does) with
    // its lifetime, and how long to wait before loading. For SharePoint:
    // `signOut` (WebSso.signedOut, as Main.qml calls it), then the cookie
    // set (`site`), and whether it is one from before the sign-out (`late`).
    // `held`: the player opens at once, while SharePoint's cookies are said
    // to be under way, and the cookie comes that much later.
    readonly property var steps: [
        // Off-origin, http:// on the same host and off it, the same host
        // (allowed) and a lookalike, each a redirect from the sign-in host
        // (set afresh for each: its sign-in request takes it out after).
        { url: "https://login.microsoftonline.com/start/offorigin", credential: first },
        { url: "https://login.microsoftonline.com/start/downgrade", credential: first },
        { url: "https://login.microsoftonline.com/start/downgrade-off", credential: first },
        { url: "https://login.microsoftonline.com/start/same", credential: first },
        { url: "https://login.microsoftonline.com/start/lookalike", credential: first },
        // Lookalike hosts and plain http loaded directly, while it is set.
        { url: "https://login.microsoftonline.com.attacker.test/landing/lookalike", credential: first },
        { url: "https://xlogin.microsoftonline.com/landing/lookalike", credential: first },
        { url: "http://login.microsoftonline.com/landing/plain", credential: first },
        // Another account's credential replaces the first.
        { url: "https://login.microsoftonline.com/landing/switched", credential: second },
        // Signed out: none.
        { url: "https://login.microsoftonline.com/landing/cleared", credential: "" },
        // Used: its sign-in request takes it out a few seconds later.
        { url: "https://login.microsoftonline.com/landing/use-1", credential: first },
        { url: "https://login.microsoftonline.com/landing/use-2", wait: 4000 },
        // Unused, it goes at its lifetime (an off-host page meanwhile).
        { url: "https://capture.test/landing/expiry-start", credential: first, lifetime: 1500 },
        { url: "https://login.microsoftonline.com/landing/expired", wait: 3000 },
        // Qt's default profile never gets it, even while it is set.
        { url: "https://login.microsoftonline.com/landing/default", credential: first, view: "default" },
        // SharePoint's cookie: its own host, a redirect off it, the
        // tenant's other host, a lookalike and plain http.
        { url: "https://contoso.sharepoint.com/landing/site-1", site: siteFirst },
        { url: "https://contoso.sharepoint.com/start/site-off" },
        { url: "https://contoso-my.sharepoint.com/landing/site-other" },
        { url: "https://contoso.sharepoint.com.attacker.test/landing/site-lookalike" },
        { url: "http://contoso.sharepoint.com/landing/site-plain" },
        { url: "https://contoso.sharepoint.com/landing/site-default", view: "default" },
        // The next fetch's replaces it.
        { url: "https://contoso.sharepoint.com/landing/site-2", site: siteSecond },
        // Signed out: none, and none from a fetch that was still running.
        { url: "https://contoso.sharepoint.com/landing/site-gone", signOut: true },
        { url: "https://contoso.sharepoint.com/landing/site-late", site: siteFirst, late: true },
        // The next account's own.
        { url: "https://contoso.sharepoint.com/landing/site-next", site: siteSecond },
        { url: "https://contoso.sharepoint.com/landing/site-end", signOut: true },
        { url: "https://contoso.sharepoint.com/landing/site-held", site: siteFirst, held: 1500 }
    ]
    property int step: -1
    property WebEngineProfilePrototype prototype: WebEngineProfilePrototype {
        storageName: "ost-websso-redirect-test"
    }
    function loaded(request) {
        if (request.status === WebEngineView.LoadSucceededStatus || request.status === WebEngineView.LoadFailedStatus) {
            console.warn("WEBSSOREDIRECT loaded", t.step, request.status === WebEngineView.LoadSucceededStatus ? "ok" : "failed", request.url)
            next.restart()
        }
    }
    WebEngineView {
        id: view
        width: parent.width / 2
        height: parent.height
        onLoadingChanged: request => t.loaded(request)
    }
    // (No profile set: Qt's default profile.)
    WebEngineView {
        id: plain
        x: parent.width / 2
        width: parent.width / 2
        height: parent.height
        onLoadingChanged: request => t.loaded(request)
    }
    // The player, as the recap opens it.
    Component {
        id: playerView
        PinnedPlayerWeb {
            anchors.fill: parent
            backend: null
            webProfile: ({ theme: t.th, shared: () => view.profile, ssoObject: () => t.sso })
            onLoadingChanged: request => t.loaded(request)
        }
    }
    property bool heldEarly: false
    Timer {
        id: held
        onTriggered: {
            const s = t.steps[t.step]
            t.heldEarly = JSON.parse(t.sso.harnessRedirectHits() || "[]").some(h => s.url.endsWith(h.host + h.path))
            // As the refresher does: the cookie, then the pages.
            t.siteSet = t.sso.harnessSiteCookie(view.profile, t.siteHost, s.site, false) && t.siteSet
            t.sso.sharePointPending = false
        }
    }
    // The next page a second after one finished (or ten seconds after it
    // began, if it never does).
    Timer { id: next; interval: 1000; onTriggered: t.go() }
    Timer { id: stuck; interval: 10000; onTriggered: { console.warn("WEBSSOREDIRECT step", t.step, "didn't finish"); t.go() } }
    property bool attached: true
    property bool siteSet: true
    property bool lateSet: false
    function go() {
        step++
        if (step >= steps.length) { judge(); return }
        const s = steps[step]
        if (s.wait) { later.interval = s.wait; later.restart() } else load()
    }
    Timer { id: later; onTriggered: t.load() }
    function load() {
        const s = steps[step]
        if (s.held) {
            stuck.restart()
            sso.sharePointPending = true
            playerView.createObject(t, { player: s.url })
            held.interval = s.held
            held.restart()
            return
        }
        const lifetime = s.lifetime || 60000
        if (s.credential !== undefined) {
            attached = sso.harnessRedirectCredential(view.profile, s.credential, lifetime) && attached
            // (The default profile is offered it too: the plugin refuses.)
            if (s.view === "default") sso.harnessRedirectCredential(plain.profile, s.credential, lifetime)
        }
        if (s.signOut) sso.signedOut()
        if (s.site) {
            const set = sso.harnessSiteCookie(view.profile, siteHost, s.site, !!s.late)
            if (s.late) lateSet = set || lateSet
            else siteSet = set && siteSet
        }
        stuck.restart()
        if (s.view === "default") plain.url = s.url
        else view.url = s.url
    }
    function judge() {
        stuck.stop()
        const hits = JSON.parse(sso.harnessRedirectHits() || "[]")
        const named = v => v === null || v === undefined ? "none" : v === "" ? "empty" : v === first || v === siteFirst ? "FIRST" : v === second || v === siteSecond ? "SECOND" : "other"
        for (const h of hits)
            console.warn("WEBSSOREDIRECT hit", h.scheme, h.host, h.path.slice(0, 60), "credential:", named(h.credential), "site:", named(h.site))
        const signIn = h => h.scheme === "https" && h.host === "login.microsoftonline.com"
        const at = (host, path) => hits.filter(h => h.host === host && h.path === path)
        const leaks = hits.filter(h => !!h.credential && !signIn(h))
        const fails = []
        if (!attached) fails.push("the sign-in plugin isn't there (libost-websso.so beside ost-desktop)")
        if (leaks.length) fails.push("the credential left the sign-in host: " + JSON.stringify(leaks.map(h => h.scheme + "://" + h.host + h.path)))
        if (!at("login.microsoftonline.com", "/start/offorigin").some(h => signIn(h) && h.credential === first))
            fails.push("the sign-in request had no credential (the plugin didn't set it)")
        if (!at("login.microsoftonline.com", "/landing/switched").some(h => h.credential === second))
            fails.push("another account's credential didn't replace the first")
        if (at("login.microsoftonline.com", "/landing/cleared").some(h => !!h.credential))
            fails.push("the credential stayed after signing out")
        if (at("login.microsoftonline.com", "/landing/default").some(h => !!h.credential))
            fails.push("Qt's default profile got the credential")
        if (!at("login.microsoftonline.com", "/landing/use-1").some(h => h.credential === first))
            fails.push("the credential wasn't there for its sign-in request")
        if (at("login.microsoftonline.com", "/landing/use-2").some(h => !!h.credential))
            fails.push("the credential stayed after its sign-in request")
        if (at("login.microsoftonline.com", "/landing/expired").some(h => !!h.credential))
            fails.push("the credential stayed past its lifetime")
        // SharePoint's cookie.
        if (!siteSet) fails.push("SharePoint's cookie wasn't set")
        if (lateSet) fails.push("SharePoint's cookie from before the sign-out was set after it")
        const siteLeaks = hits.filter(h => !!h.site && !(h.scheme === "https" && h.host === siteHost))
        if (siteLeaks.length) fails.push("SharePoint's cookie left its host: " + JSON.stringify(siteLeaks.map(h => h.scheme + "://" + h.host + h.path)))
        for (const [path, value] of [["site-1", siteFirst], ["site-default", null], ["site-2", siteSecond], ["site-gone", null], ["site-late", null], ["site-next", siteSecond], ["site-end", null], ["site-held", siteFirst]])
            if (at(siteHost, "/landing/" + path).some(h => (h.site || null) !== value))
                fails.push("SharePoint's cookie at " + path + " isn't " + named(value))
        if (heldEarly) fails.push("a SharePoint player was asked for before its cookie was in")
        const wanted = [
            ["capture.test", "/landing/offorigin"],
            ["login.microsoftonline.com", "/landing/downgrade"],
            ["capture.test", "/landing/downgrade-off"],
            ["login.microsoftonline.com", "/landing/same"],
            ["login.microsoftonline.com.attacker.test", "/landing/redirect-lookalike"],
            ["login.microsoftonline.com.attacker.test", "/landing/lookalike"],
            ["xlogin.microsoftonline.com", "/landing/lookalike"],
            ["login.microsoftonline.com", "/landing/plain"],
            ["login.microsoftonline.com", "/landing/switched"],
            ["login.microsoftonline.com", "/landing/cleared"],
            ["login.microsoftonline.com", "/landing/use-1"],
            ["login.microsoftonline.com", "/landing/use-2"],
            ["capture.test", "/landing/expiry-start"],
            ["login.microsoftonline.com", "/landing/expired"],
            ["login.microsoftonline.com", "/landing/default"],
            ["capture.test", "/landing/site-off"],
            ["contoso-my.sharepoint.com", "/landing/site-other"],
            ["contoso.sharepoint.com.attacker.test", "/landing/site-lookalike"],
            [siteHost, "/landing/site-plain"],
            [siteHost, "/landing/site-1"],
            [siteHost, "/landing/site-default"],
            [siteHost, "/landing/site-2"],
            [siteHost, "/landing/site-gone"],
            [siteHost, "/landing/site-late"],
            [siteHost, "/landing/site-next"],
            [siteHost, "/landing/site-end"],
            [siteHost, "/landing/site-held"]
        ]
        const missing = wanted.filter(w => !at(w[0], w[1]).length).map(w => w[0] + w[1])
        if (missing.length) fails.push("never reached: " + missing.join(" "))
        if (fails.length) console.warn("WEBSSOREDIRECT FAIL", fails.join("; "))
        else console.warn("WEBSSOREDIRECT PASS", hits.length, "requests; the credential only on https://login.microsoftonline.com, replaced by a new account's, gone after signing out, after its sign-in request and at its lifetime, never in the default profile")
        Qt.quit()
    }
    Component.onCompleted: {
        // (Its own profile, made now: a binding would read the prototype
        // before it is set.)
        view.profile = t.prototype.instance()
        go()
    }
}
