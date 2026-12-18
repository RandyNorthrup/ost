// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --app-card-messages --app-card-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --app-card-test[=<text>] with --shots=<dir>: in the test group chat, type a
    // link to a site with a Teams app (default a Wikipedia page) into
    // compose as keys, log the app's card (APPCARD compose) and capture
    // app-card-compose.png; --app-card-collapse collapses it first
    // (app-card-collapsed.png); --app-card-send sends it and logs the sent
    // message's card or preview (APPCARD sent, app-card-sent.png).
    // --app-card-messages only captures the chat's newest messages
    // (app-card-messages.png) and logs their link cards.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--app-card-test") || a === "--app-card-messages") && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property bool signInOpened: false
        onTriggered: {
            const st = step++
            const args = Qt.application.arguments
            const dir = (args.find(a => a.startsWith("--shots=")) || "--shots=/tmp/act").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const arg = args.find(a => a.startsWith("--app-card-test="))
            const text = arg ? arg.split("=").slice(1).join("=") : "OST app card test https://en.wikipedia.org/wiki/Lighthouse "
            const c = conversation.composeForTest()
            const linkCards = () => (conversation.messages || []).filter(m => (m.cards || []).some(k => k.link_card) || m.url_preview).slice(-3)
            if (st === 0) { const ch = harness.testGroupChat(); if (!ch) { harness.stopNoTestChat(); return } rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
            else if (args.indexOf("--app-card-messages") >= 0) {
                if (st === 3) { conversation.jumpToNewest(); for (const m of linkCards()) console.warn("APPCARD message", m.id, JSON.stringify((m.cards || []).map(k => ({ link: k.link_card, app: k.app_name, type: k.content_type, title: (k.content || {}).title }))), "preview", JSON.stringify(m.url_preview || null)); shot("app-card-messages") }
                else if (st > 3) Qt.quit()
            }
            else if (st === 1) {
                // A draft left in the box (Teams takes the first link): start clean.
                if (args.indexOf("--app-card-signin") >= 0 || args.indexOf("--app-card-clear") >= 0) { c.clear(); chatBackend.setDraft(chatBackend.currentChatId, "") }
                if (args.indexOf("--app-card-clear") >= 0) { Qt.quit(); return }
                conversation.focusCompose(); linkTyper.typeText(text)
            }
            else if (st === 4) { console.warn("APPCARD compose", JSON.stringify(c.appCard), "shown", c.appCardShown, "preview", JSON.stringify(c.urlPreview)); shot("app-card-compose") }
            // --app-card-signin: Teams' permission card as a person would
            // use it: Show Preview (installs the app for you), then Sign in
            // (the app's sign-in window, as Teams opens it); the window's
            // page is logged every 15 s while you sign in there (up to
            // 10 minutes), then the card the app gives afterwards.
            else if (st >= 5 && args.indexOf("--app-card-signin") >= 0) {
                const card = c.appCard || {}, w = c.lastAuthWindow
                if (st === 5 && card.permission === "install") { console.warn("APPCARD show preview"); c.showPreview() }
                else if (card.permission === "auth" && w && !signInOpened) { signInOpened = true; console.warn("APPCARD sign-in window opened by itself (Teams' auto popup)"); shot("app-card-signin-card") }
                else if (card.permission === "auth" && !w && !signInOpened) { signInOpened = true; console.warn("APPCARD sign in", (card.auth_url || "").split("?")[0], JSON.stringify(card.valid_domains)); shot("app-card-signin-card"); c.openAppAuth(card.auth_url, card.valid_domains || []) }
                else if (st % 5 === 0) console.warn("APPCARD signin state", JSON.stringify({ permission: card.permission || "", type: card.content_type || "", window: w ? String(w.title).split("?")[0] : "", opened: signInOpened }))
                if (signInOpened && !card.permission && card.content_type) { console.warn("APPCARD signed in", JSON.stringify(card).slice(0, 4000)); shot("app-card-signed-in"); c.clear(); Qt.quit() }
                if (st > 210) { console.warn("APPCARD signin gave up"); c.clear(); Qt.quit() }
                return
            }
            else if (st === 5 && args.indexOf("--app-card-collapse") >= 0) c.setAppCard({ collapsed: true })
            else if (st === 6 && args.indexOf("--app-card-collapse") >= 0) { console.warn("APPCARD collapsed", c.appCardCollapsedShown, JSON.stringify(c.shownPreview)); shot("app-card-collapsed") }
            else if (st === 7 && args.indexOf("--app-card-send") >= 0) { console.warn("APPCARD send", c.appCardForSend().length > 0, c.previewForSend()); conversation.sendCompose() }
            else if (st === 10 && args.indexOf("--app-card-send") >= 0) { conversation.jumpToNewest(); const m = linkCards().pop(); console.warn("APPCARD sent", m ? m.id + " " + JSON.stringify((m.cards || []).map(k => ({ link: k.link_card, app: k.app_name, type: k.content_type }))) + " preview " + JSON.stringify(m.url_preview || null) : "none"); shot("app-card-sent") }
            else if (st > 11 || (st > 7 && args.indexOf("--app-card-send") < 0)) { c.clear(); Qt.quit() }
        }
    }
    ]
}
