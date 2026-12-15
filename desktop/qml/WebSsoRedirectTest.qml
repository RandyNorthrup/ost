// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtWebEngine

// --websso-redirect-test (test-harness builds; TASK-0773, Codex P1): the
// identity broker's credential (its PRT SSO cookie) reaches
// https://login.microsoftonline.com and nothing else, redirects included;
// a new account's replaces it; signing out takes it out; and it never goes
// into Qt's default profile, which other web views fall back to. The real
// sign-in plugin, with stand-in credentials (WebSso.harnessRedirectCredential),
// on a profile of its own; the pages come through
// src/websso_redirect_test.rs's local proxy, which keeps the real host
// names. Each page is loaded in turn, then what the servers saw is judged.
// Logs WEBSSOREDIRECT lines, then quits.
Item {
    id: t
    required property var sso
    width: 640
    height: 480
    readonly property string first: "ost-harness-stand-in-credential"
    readonly property string second: "ost-harness-second-account-credential"
    // Each step: the page, the view that loads it, and the credential set
    // first (undefined: as it is; "": taken out, as signing out does).
    readonly property var steps: [
        // Off-origin, http:// on the same host and off it, the same host
        // (allowed) and a lookalike, each a redirect from the sign-in host.
        { url: "https://login.microsoftonline.com/start/offorigin", credential: first },
        { url: "https://login.microsoftonline.com/start/downgrade" },
        { url: "https://login.microsoftonline.com/start/downgrade-off" },
        { url: "https://login.microsoftonline.com/start/same" },
        { url: "https://login.microsoftonline.com/start/lookalike" },
        // Lookalike hosts and plain http loaded directly.
        { url: "https://login.microsoftonline.com.attacker.test/landing/lookalike" },
        { url: "https://xlogin.microsoftonline.com/landing/lookalike" },
        { url: "http://login.microsoftonline.com/landing/plain" },
        // Another account's credential replaces the first.
        { url: "https://login.microsoftonline.com/landing/switched", credential: second },
        // Signed out: none.
        { url: "https://login.microsoftonline.com/landing/cleared", credential: "" },
        // Qt's default profile never gets it, even while it is set.
        { url: "https://login.microsoftonline.com/landing/default", credential: first, view: "default" }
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
    // The next page a second after one finished (or ten seconds after it
    // began, if it never does).
    Timer { id: next; interval: 1000; onTriggered: t.go() }
    Timer { id: stuck; interval: 10000; onTriggered: { console.warn("WEBSSOREDIRECT step", t.step, "didn't finish"); t.go() } }
    property bool attached: true
    function go() {
        step++
        if (step >= steps.length) { judge(); return }
        const s = steps[step]
        if (s.credential !== undefined) {
            attached = sso.harnessRedirectCredential(view.profile, s.credential) && attached
            // (The default profile is offered it too: the plugin refuses.)
            if (s.view === "default") sso.harnessRedirectCredential(plain.profile, s.credential)
        }
        stuck.restart()
        if (s.view === "default") plain.url = s.url
        else view.url = s.url
    }
    function judge() {
        stuck.stop()
        const hits = JSON.parse(sso.harnessRedirectHits() || "[]")
        const named = v => v === null || v === undefined ? "none" : v === "" ? "empty" : v === first ? "FIRST" : v === second ? "SECOND" : "other"
        for (const h of hits)
            console.warn("WEBSSOREDIRECT hit", h.scheme, h.host, h.path.slice(0, 60), "credential:", named(h.credential))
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
            ["login.microsoftonline.com", "/landing/default"]
        ]
        const missing = wanted.filter(w => !at(w[0], w[1]).length).map(w => w[0] + w[1])
        if (missing.length) fails.push("never reached: " + missing.join(" "))
        if (fails.length) console.warn("WEBSSOREDIRECT FAIL", fails.join("; "))
        else console.warn("WEBSSOREDIRECT PASS", hits.length, "requests; the credential only on https://login.microsoftonline.com, replaced by a new account's, gone after signing out, never in the default profile")
        Qt.quit()
    }
    Component.onCompleted: {
        // (Its own profile, made now: a binding would read the prototype
        // before it is set.)
        view.profile = t.prototype.instance()
        go()
    }
}
