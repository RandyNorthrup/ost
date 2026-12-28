// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import QtQuick.Controls
import com.ost.desktop
import "../qml" as Ost

// The small windows that draw a card of their own can be read in High
// contrast, at rest and with the pointer on each of their buttons, whose
// fill is light there (TASK-1309): the alert that someone asks for control
// or has it ("Give control" and "Take control" were white on light blue), a
// status banner, the bar while you share your screen and the tray you share
// from (what is switched on was white on light blue in both). Measured as
// drawn (InkTestCase.qml), light and dark too. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ picture: "" }) }
    CallBackend { id: callBackend }
    Component.onCompleted: { Backends.core = backend; Backends.call = callBackend }

    // The call the sharing bar belongs to: Mic, Camera and Annotate are on.
    QtObject {
        id: fakeCall
        property var presentingState: ({ mode: "ContentOnly", optimize: true, control: { controllable: ["8:orgid:ann"], state: "" } })
        property var roster: [{ id: "8:orgid:ann", name: "Ann Lee" }]
        property bool cameraOn: true
        property bool canVideo: true
        property bool hasAudio: true
        property bool muted: false
        property bool shareIncludeSound: true
        property bool annotating: true
        property bool annotationBusy: false
        property bool annotationFailedNotice: false
        property string controlAlert: ""
        property int seconds: 5
        function clock(s) { return "00:05" }
    }

    Rectangle { id: page; anchors.fill: parent; color: theme.surface }

    Component { id: controlAlert; Ost.ControlAlert { x: 20; y: 20 } }
    Component { id: statusBanner; Ost.StatusBanner { th: theme; x: 20; y: 20; width: 500; dismissible: true } }
    Component { id: sharingBar; Ost.SharingControlBar { call: fakeCall; kind: "screen"; pinned: true } }
    Component { id: shareTray; Ost.ShareTray { x: 100; y: 100; cameraOn: true; mode: "SideBySide"; pptFiles: [{ name: "Quarterly review.pptx" }] } }

    InkTestCase {
        name: "SmallWindowsInHighContrast"
        when: windowShown

        function cleanup() { theme.highContrast = false; theme.dark = false; mouseMove(top, 899, 699) }

        function rows(states) {
            const out = []
            for (const t of themes) for (const s of states) out.push(Object.assign({}, s, { tag: t[0] + ", " + s.tag, dark: t[1], hc: t[2] }))
            return out
        }
        function look(row) { theme.dark = row.dark; theme.highContrast = row.hc }
        /// What can be pressed in `root`.
        function controls(root) {
            const roles = [Accessible.Button, Accessible.RadioButton, Accessible.MenuItem, Accessible.ListItem, Accessible.CheckBox], out = []
            const go = it => {
                if (!it.visible) return
                if (it.enabled && roles.indexOf(it.Accessible.role) >= 0 && it.width > 0) out.push(it)
                for (const c of it.children) go(c)
            }
            go(root)
            return out
        }
        /// `root` can be read at rest and with the pointer on each of its
        /// controls, which are named `names`.
        function readable(root, names) {
            wait(50)
            compare(faint(root), "", "at rest")
            const all = controls(root)
            compare(all.map(c => c.Accessible.name), names, "its controls")
            for (const c of all) {
                mouseMove(c, c.width / 2, c.height / 2)
                wait(20)
                compare(faint(root), "", c.Accessible.name + " under the mouse")
            }
        }

        function test_the_control_alert_data() {
            return rows([
                { tag: "asks for control", alert: { kind: "request", text: "Lee Gu is requesting control", mri: "" }, names: ["Deny", "Give control"] },
                { tag: "has control", alert: { kind: "has", text: "Lee Gu has control", mri: "" }, names: ["Take control"] },
                { tag: "a note", alert: { kind: "note", text: "Lee Gu gave up control" }, names: ["Dismiss"] }
            ])
        }
        function test_the_control_alert(row) {
            look(row)
            const a = createTemporaryObject(controlAlert, page, { alert: row.alert })
            verify(a)
            readable(a, row.names)
        }

        function test_a_status_banner_data() {
            return rows([{ tag: "an error", kind: "error" }, { tag: "information", kind: "info" }])
        }
        function test_a_status_banner(row) {
            look(row)
            const b = createTemporaryObject(statusBanner, page, { kind: row.kind, title: "Offline", text: "Can't reach the service" })
            verify(b)
            readable(b, ["Dismiss"])
        }

        function test_the_sharing_bar_data() { return rows([{ tag: "expanded", expanded: true }, { tag: "minimized", expanded: false }]) }
        function test_the_sharing_bar(row) {
            look(row)
            const b = createTemporaryObject(sharingBar, top)
            verify(b)
            b.visible = true
            b.expanded = row.expanded
            readable(b.contentItem, row.expanded
                ? ["Dragger", "Mute mic", "Turn camera off", "Give control", "Share sound", "Optimize", "Layout", "Annotate", "More", "Stop sharing", "Unpin toolbar"]
                : ["Dragger", "You're sharing your screen", "Stop sharing"])
        }

        function test_the_sharing_bars_menus_data() {
            return rows([{ tag: "Layout", menu: "Layout", names: ["Content only", "Standout", "Side-by-side", "Reporter"] },
                         { tag: "Give control", menu: "Give control", names: ["Ann Lee"] }])
        }
        function test_the_sharing_bars_menus(row) {
            look(row)
            const b = createTemporaryObject(sharingBar, top)
            verify(b)
            b.visible = true
            wait(50)
            mouseClick(button(b.contentItem, row.menu))
            const menu = b.Overlay.overlay
            tryVerify(() => controls(menu).length === row.names.length, 2000, "the menu is open")
            readable(menu, row.names)
        }

        function test_the_share_tray_data() {
            return rows([
                { tag: "its first page", drill: "", names: ["Include sound", "Content only", "Standout", "Side-by-side", "Reporter", "Add background", "Screen 1", "Opens list of active windows",
                    "Share Microsoft Whiteboard Start Whiteboard", "Content from camera Share a document, a whiteboard, and more", "Quarterly review.pptx", "Browse OneDrive", "Browse my computer"] },
                { tag: "the content camera", drill: "camera", names: ["Back to share tray main content", "Whiteboard Use your device's camera to share a nearby whiteboard.",
                    "Document Use an external camera to share a document.", "Video Share live video in real time."] }
            ])
        }
        function test_the_share_tray(row) {
            look(row)
            const t = createTemporaryObject(shareTray, top)
            verify(t)
            t.open()
            tryVerify(() => t.opened, 2000)
            t.drill = row.drill
            wait(50)
            const card = t.contentItem.parent
            readable(card, row.names)
            t.close()
        }
    }
}
