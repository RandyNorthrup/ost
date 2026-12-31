// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtWebEngine
import com.ost.desktop
import "../qml" as Ost

// The keyboard's outline on small controls and dialogs in High contrast
// (TASK-1280): there a primary button is white and what the mouse is on is
// #1AEBFF, and a white outline drawn inside either can't be seen. Tab goes
// through each, the mouse on every stop too, and the outline as drawn is
// compared with what it lies on, also as drawn (WCAG 1.4.11: 3 to 1). Real
// key and mouse events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Ost.Theme { id: theme; dark: true; highContrast: true }
    Backend { id: backend }
    QtObject {
        id: signIn
        readonly property string deviceSignInJson: JSON.stringify({ state: "waiting", code: "ABCD-EFGH", url: "https://example.com/device" })
    }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }
    Rectangle { anchors.fill: parent; color: theme.surface }
    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; color: "transparent"; activeFocusOnTab: true }

    // One control or dialog at a time.
    Loader { id: one; x: 100; y: 100; onLoaded: if (item.parent === one && !item.width) item.width = 500 }
    Component { id: statusBanner; Ost.StatusBanner { width: 500; th: theme; text: "Couldn't save"; dismissible: true } }
    Component { id: closeButton; Ost.PopupCloseButton { th: theme } }
    Component { id: loadError; Ost.MessagesLoadError { width: 500; height: 300; th: theme; error: "No answer" } }
    Component { id: cancelButton; Ost.PreJoinCancelButton { th: theme } }
    Component { id: signInCard; Ost.DeviceSignInCard { width: 500; th: theme; backend: signIn } }
    Component { id: choices; Ost.CompanionSelection { width: 600; height: 400; keyboardNav: true } }
    Component { id: secondary; Ost.SettingsParts.Button { label: "Secondary" } }
    Component { id: primary; Ost.SettingsParts.Button { label: "Primary"; primary: true } }
    Component { id: formatBar; Ost.FormatBar { width: 700 } }

    Ost.CameraPermissionCoachmark { id: coachmark; parent: top; x: 100; y: 100; th: theme; detail: "Allow it."; canOpenSettings: true }
    Ost.RingOthersDialog { id: ringOthers; th: theme; members: [{ mri: "8:orgid:a", name: "Alex" }, { mri: "8:orgid:b", name: "Robin" }] }
    Ost.AudioDropInRoster { id: roster; x: 100; y: 100; th: theme; inCall: true; people: [{ mri: "8:orgid:a", name: "Alex", presence: "" }] }
    Ost.SectionDialog { id: section }
    Ost.WebAuthDialog { id: webAuth; th: theme }
    QtObject {
        id: request
        property int state: WebEngineWebAuthUxRequest.WebAuthUxState.SelectAccount
        property var userNames: ["alex@example.com", "robin@example.com"]
        property var pinRequest: null
        property int requestFailureReason: 0
        property string relyingPartyId: "example.com"
        function cancel() {}
        function setSelectedAccount(name) {}
    }

    KeyTestCase {
        id: t
        name: "OutlinesInHighContrast"

        function cleanup() {
            for (const p of [coachmark, ringOthers, roster, section, webAuth]) p.close()
            one.sourceComponent = null
            mouseMove(top, 890, 690)
            guarded()
        }
        /// The outline of what has the focus: a border of 2 px around it, its
        /// background's or a child's.
        function outlineOf(it) {
            for (const c of [it, it.background].concat(Array.from(it.children), it.background ? Array.from(it.background.children) : []))
                if (c && c.visible && c.border && c.border.width === 2) return c
            return null
        }
        function measured(what) {
            const it = focused(), o = outlineOf(it)
            verify(o, what + " shows an outline")
            return drawnContrast(o, o.width > it.width, what)
        }
        /// Every Tab stop, at rest and with the mouse on it. (Not a text
        /// field, which shows the focus by its own line and cursor.)
        function walk_through(what, stops) {
            const seen = [], faint = []
            for (let i = 0; i < 12; i++) {
                keyClick(Qt.Key_Tab)
                const it = focused(), name = focusName()
                if (!it || name === "opener" || seen.indexOf(name) >= 0) break
                seen.push(name)
                if (it.cursorPosition !== undefined) continue
                mouseMove(top, 890, 690)
                const rest = measured(what + ", " + name)
                mouseMove(it, it.width / 2, it.height / 2)
                wait(30)
                const over = measured(what + ", " + name + " under the mouse")
                if (rest < 3) faint.push(name + " " + rest.toFixed(1))
                if (over < 3) faint.push(name + " under the mouse " + over.toFixed(1))
            }
            compare(seen, stops, what + "'s stops")
            compare(faint, [], what + ": outlines under 3 to 1")
        }

        function test_small_controls_data() {
            return [
                { tag: "status line", make: statusBanner, stops: ["Dismiss"] },
                { tag: "a popup's Close", make: closeButton, stops: ["Close"] },
                { tag: "messages didn't load", make: loadError, stops: ["Retry"] },
                { tag: "the pre-join's Cancel", make: cancelButton, stops: ["Cancel"] },
                { tag: "sign-in card", make: signInCard, stops: ["Copy code", "Open browser", "Sign in here instead"] },
                { tag: "join on this device", make: choices, stops: ["Add this device", "Transfer to this device"] },
                { tag: "Settings' button", make: secondary, stops: ["Secondary"] },
                { tag: "Settings' primary button", make: primary, stops: ["Primary"] },
            ]
        }
        function test_small_controls(data) {
            one.sourceComponent = data.make
            opener.forceActiveFocus()
            walk_through(data.tag, data.stops)
        }
        /// Along the bar to `name`, and Enter opens its popup.
        function open_from_the_bar(name) {
            opener.forceActiveFocus()
            keyClick(Qt.Key_Tab)
            for (let i = 0; i < 20 && focusName() !== name; i++) keyClick(Qt.Key_Right)
            on(name)
            keyClick(Qt.Key_Return)
        }
        function test_format_bar_popups() {
            one.sourceComponent = formatBar
            const bar = one.item, p = bar.popupsForTest(), faint = []
            const look = what => { const ratio = measured(what); if (ratio < 3) faint.push(what + " " + ratio.toFixed(1)) }
            open_from_the_bar("Font color")
            tryVerify(() => p.colors.opened)
            look(focusName())
            p.colors.close()
            open_from_the_bar("Insert link")
            tryVerify(() => p.link.opened)
            for (let i = 0; i < 2; i++) keyClick(Qt.Key_Tab)
            on("Cancel")
            mouseMove(focused(), 10, 10)
            wait(30)
            look("Cancel under the mouse")
            keyClick(Qt.Key_Backtab)
            for (const c of "example.com") keyClick(c)
            keyClick(Qt.Key_Tab); keyClick(Qt.Key_Tab)
            on("Insert")
            look("Insert")
            p.link.close()
            bar.width = 360
            waitForRendering(bar)
            open_from_the_bar("More options")
            tryVerify(() => p.overflow.opened)
            look("a row of More options")
            for (let i = 0; i < 20 && focusName().indexOf("nsert table") < 0; i++) keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => p.tableGrid.opened)
            look(focusName())
            p.tableGrid.close(); p.overflow.close()
            compare(faint, [], "outlines under 3 to 1")
        }
        function test_camera_coachmark() {
            coachmark.open()
            tryVerify(() => coachmark.opened)
            walk_through("camera coachmark", ["Close permission coachmark", "Open privacy settings"])
        }
        function test_ring_others() {
            ringOthers.ask()
            tryVerify(() => ringOthers.opened)
            walk_through("ring others", ["Alex", "Robin", "Ring all", "Ring", "close dialog"])
        }
        function test_drop_in_roster() {
            roster.open()
            tryVerify(() => roster.opened)
            walk_through("drop-in roster", ["Ring others to join"])
        }
        function test_section_dialog() {
            section.create("", "")
            section.setNameForTest("Work")
            tryVerify(() => section.opened)
            walk_through("new section", ["Enter a section name", "Clear", "Cancel", "Create", "Add icon"])
        }
        function test_security_key_dialog() {
            webAuth.show(request)
            tryVerify(() => webAuth.opened)
            webAuth.chosen = 0
            walk_through("security key", ["alex@example.com", "robin@example.com", "Cancel", "Continue", "Close"])
        }
    }
}
