// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtWebEngine

// --websso-redirect-test (test-harness builds; TASK-0773, Codex P1): the
// identity broker's credential header reaches https://login.microsoftonline.com
// and nothing else, redirects included. The real sign-in plugin, with a
// stand-in credential (WebSso.harnessRedirectAttach), on a profile of its
// own; the pages come from src/websso_redirect_test.rs's local servers,
// which Chromium's host mapping puts behind the real host names. Each page
// is loaded in turn, then what the servers saw is judged: a credential on
// any request but https://login.microsoftonline.com fails; so does a step
// that never arrived, or a sign-in request without the credential (the
// interceptor didn't run). Logs WEBSSOREDIRECT lines, then quits.
Item {
    id: t
    required property var sso
    width: 640
    height: 480
    readonly property string credential: "ost-harness-stand-in-credential"
    readonly property var steps: [
        // Off-origin, an http:// downgrade, the same host (allowed) and a
        // lookalike, each a redirect from the sign-in host.
        "https://login.microsoftonline.com/start/offorigin",
        "https://login.microsoftonline.com/start/downgrade",
        "https://login.microsoftonline.com/start/downgrade-off",
        "https://login.microsoftonline.com/start/same",
        "https://login.microsoftonline.com/start/lookalike",
        // Lookalike hosts and plain http loaded directly.
        "https://login.microsoftonline.com.attacker.test/landing/lookalike",
        "https://xlogin.microsoftonline.com/landing/lookalike",
        "http://login.microsoftonline.com/landing/plain"
    ]
    property int step: -1
    property WebEngineProfilePrototype prototype: WebEngineProfilePrototype {
        storageName: "ost-websso-redirect-test"
    }
    WebEngineView {
        id: view
        anchors.fill: parent
        onLoadingChanged: request => {
            if (request.status === WebEngineView.LoadSucceededStatus || request.status === WebEngineView.LoadFailedStatus) {
                console.warn("WEBSSOREDIRECT loaded", t.step, request.status === WebEngineView.LoadSucceededStatus ? "ok" : "failed", request.url)
                next.restart()
            }
        }
    }
    // The next page a second after one finished (or ten seconds after it
    // began, if it never does).
    Timer { id: next; interval: 1000; onTriggered: t.go() }
    Timer { id: stuck; interval: 10000; onTriggered: { console.warn("WEBSSOREDIRECT step", t.step, "didn't finish"); t.go() } }
    function go() {
        step++
        if (step >= steps.length) { judge(); return }
        stuck.restart()
        view.url = steps[step]
    }
    function judge() {
        stuck.stop()
        const hits = JSON.parse(sso.harnessRedirectHits() || "[]")
        for (const h of hits)
            console.warn("WEBSSOREDIRECT hit", h.scheme, h.host, h.path, "credential:", h.credential === null ? "none" : h.credential === "" ? "empty" : h.credential === credential ? "SET" : "other")
        const signIn = h => h.scheme === "https" && h.host === "login.microsoftonline.com"
        const leaks = hits.filter(h => !!h.credential && !signIn(h))
        const control = hits.some(h => signIn(h) && h.path === "/start/offorigin" && h.credential === credential)
        const landed = (host, path) => hits.some(h => h.host === host && h.path === path)
        const wanted = [
            ["capture.test", "/landing/offorigin"],
            ["login.microsoftonline.com", "/landing/downgrade"],
            ["capture.test", "/landing/downgrade-off"],
            ["login.microsoftonline.com", "/landing/same"],
            ["login.microsoftonline.com.attacker.test", "/landing/redirect-lookalike"],
            ["login.microsoftonline.com.attacker.test", "/landing/lookalike"],
            ["xlogin.microsoftonline.com", "/landing/lookalike"],
            ["login.microsoftonline.com", "/landing/plain"]
        ]
        const missing = wanted.filter(w => !landed(w[0], w[1])).map(w => w[0] + w[1])
        if (leaks.length)
            console.warn("WEBSSOREDIRECT FAIL the credential left the sign-in host:", JSON.stringify(leaks))
        else if (!control)
            console.warn("WEBSSOREDIRECT FAIL the sign-in request had no credential (the interceptor didn't run)")
        else if (missing.length)
            console.warn("WEBSSOREDIRECT FAIL never reached:", missing.join(" "))
        else
            console.warn("WEBSSOREDIRECT PASS", hits.length, "requests; the credential only on https://login.microsoftonline.com")
        Qt.quit()
    }
    Component.onCompleted: {
        // (Its own profile, made now: a binding would read the prototype
        // before it is set.)
        view.profile = t.prototype.instance()
        if (!sso.harnessRedirectAttach(view.profile)) {
            console.warn("WEBSSOREDIRECT FAIL the sign-in plugin isn't there (libost-websso.so beside ost-desktop)")
            Qt.quit()
            return
        }
        go()
    }
}
