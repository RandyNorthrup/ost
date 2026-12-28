// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// An app's link card by keyboard (AppLinkCard.qml, TASK-0857): Collapse
// preview, Remove URL Preview, the permission link and Settings are Tab stops
// pressed once by Enter or Space; the card collapsed or removed from there,
// the focus is on the stop before it (in the compose box, the message or its
// tools), not on a button that is gone. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 500

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    AppHostBackend { id: appHostBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.appHost = appHostBackend; Backends.settings = settingsBackend }
    Ost.Theme { id: theme }

    // A Tab stop, the card, a Tab stop.
    Component {
        id: hostC
        Item {
            property alias before: beforeStop
            property alias card: linkCard
            Item { id: beforeStop; objectName: "before"; activeFocusOnTab: true }
            Ost.AppLinkCard {
                id: linkCard
                property var log: []
                compose: true
                onCollapseRequested: { log = log.concat(["collapse"]); visible = false }
                onRemoveRequested: { log = log.concat(["remove"]); visible = false }
                onSettingsRequested: log = log.concat(["settings"])
                onShowPreviewRequested: log = log.concat(["preview"])
                onSignInRequested: url => log = log.concat(["sign in " + url])
            }
            Item { objectName: "after"; activeFocusOnTab: true }
        }
    }
    // (What the box reads as the app's window.)
    QtObject { id: window }
    Component { id: boxC; Ost.ComposeBox { y: 20; width: 800 } }

    TestCase {
        name: "AppLinkCardKeys"
        when: windowShown

        function init() { failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/) }
        function focused() { return top.Window.activeFocusItem }
        function nameOf(a) { return a ? String(a.Accessible.name) || a.objectName : "" }
        /// Fluent's outline shows on `a`.
        function ringed(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// The focus is on `name`, with its outline.
        function on(name, why) {
            compare(nameOf(focused()), name, why)
            if (focused().objectName !== name) verify(ringed(focused()), "the outline on " + name)
        }

        readonly property var app: ({ app_name: "Search app", app_id: "app", app_icon: "", content_type: "application/vnd.microsoft.card.thumbnail",
            content: { title: "A page", text: "About it" }, anonymous: true, privacy_url: "", terms_url: "", fromApp: true })
        function make(more, compose) {
            const h = createTemporaryObject(hostC, top)
            verify(h)
            h.card.compose = compose !== false
            h.card.appCard = Object.assign({}, app, more || {})
            waitForRendering(h.card)
            h.before.forceActiveFocus()
            return h.card
        }

        function test_compose_stops_in_reading_order() {
            const c = make()
            const names = ["Collapse preview", "Remove URL Preview", "Settings", "after"]
            for (const n of names) { keyClick(Qt.Key_Tab); on(n) }
            keyClick(Qt.Key_Backtab)
            on("Settings")
            keyClick(Qt.Key_Return)
            compare(c.log, ["settings"])
            keyClick(Qt.Key_Space)
            compare(c.log, ["settings", "settings"])
            // A sent message's card has none of them.
            make({}, false)
            keyClick(Qt.Key_Tab)
            on("after")
        }
        function test_collapse_and_remove_hand_the_focus_on_data() { return [{ tag: "collapse", tabs: 1, key: Qt.Key_Return }, { tag: "remove", tabs: 2, key: Qt.Key_Space }] }
        function test_collapse_and_remove_hand_the_focus_on(row) {
            const c = make()
            for (let i = 0; i < row.tabs; i++) keyClick(Qt.Key_Tab)
            keyClick(row.key)
            compare(c.log, [row.tag])
            verify(!c.visible)
            on("before")
            keyClick(row.key)
            compare(c.log, [row.tag], "not pressed again")
        }
        function test_the_permission_link() {
            const c = make({ permission: "install" }, false)
            keyClick(Qt.Key_Tab)
            on("Show Preview")
            keyClick(Qt.Key_Return)
            compare(c.log, ["preview"])
            c.appCard = Object.assign({}, app, { permission: "auth", auth_url: "https://example.com/a" })
            on("Sign in to view card content")
            keyClick(Qt.Key_Space)
            compare(c.log, ["preview", "sign in https://example.com/a"])
        }
        // In the real compose box: Collapse and Remove leave the keyboard on
        // the box itself. Another Enter doesn't send the message, and Tab
        // goes on in the box.
        function test_gone_in_the_compose_box_data() { return [{ tag: "Collapse preview" }, { tag: "Remove URL Preview" }] }
        function test_gone_in_the_compose_box(row) {
            const box = createTemporaryObject(boxC, top)
            verify(box)
            box.insertText("words")
            box.setAppCard(app)
            verify(box.appCardShown)
            let sent = 0
            box.submit.connect(() => sent++)
            waitForRendering(box)
            box.focusEditor()
            for (let i = 0; i < 12 && nameOf(focused()) !== row.tag; i++) keyClick(Qt.Key_Tab)
            on(row.tag)
            keyClick(Qt.Key_Return)
            verify(!box.appCardShown)
            verify(focused() === box, "on the box itself, not on " + nameOf(focused()))
            keyClick(Qt.Key_Return)
            compare(sent, 0, "another Enter doesn't send")
            keyClick(Qt.Key_Tab)
            let p = focused()
            verify(p !== box)
            while (p && p !== box) p = p.parent
            verify(p === box, "Tab goes on in the box, to " + nameOf(focused()))
        }
    }
}
