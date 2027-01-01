// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// In High contrast what is under the pointer, or checked, is light blue or
// white, and what lies on it has to turn black (Theme.onFill, TASK-1305): the
// rows and buttons of calls and meetings that kept white icons and texts
// there. Each is drawn with the pointer on it and what shows is measured in
// the picture (InkTestCase.qml). An icon in a dark slot of its own keeps its
// colour: it turned black on black there.
Item {
    id: top
    width: 1200
    height: 700

    Ost.Theme { id: theme; dark: true; highContrast: true }
    // (Theme reads the regional formats from it.)
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), appPicture: "" }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    AppHostBackend { id: appHostBackend }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: "+18055550100" }) }
    // (Main.qml's, which the rail reads by id.)
    QtObject { id: avatarHost; property var app: ({ outline: "" }) }
    // What the meeting's Apps pane asks for its apps.
    QtObject {
        id: tabs
        property string agentStoreJson: ""
        property string agentSearchJson: ""
        function meetingTabsLoad(thread) {}
        function tabStoreLoad(thread, team, kind) {
            const app = { id: "a1", name: "Forms", short: "Ask everyone", meeting: true, count: 12, average_text: "4.7", count_text: "12", privacy_url: "https://example.com/p", terms_url: "https://example.com/t" }
            agentStoreJson = JSON.stringify({ conversation: thread, mode: "tab", kind: kind, installed: [Object.assign({}, app, { id: "a2", name: "Whiteboard" })], collections: [{ apps: [app] }] })
        }
    }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.settings = settingsBackend; Backends.appHost = appHostBackend }
    Rectangle { anchors.fill: parent; color: theme.surface }
    Item { id: anchor; width: 360; height: 40; Item { id: anchorButton; x: 300; width: 32; height: 32 } }

    InkTestCase {
        name: "MeetingsInHighContrast"
        stage: top
        when: windowShown

        function init() { mouseMove(top, top.width - 1, top.height - 1) }
        /// The nearest item around `it` that passes `test`.
        function around(it, test) {
            while (it && !test(it)) it = it.parent
            verify(it)
            return it
        }
        function opened(file, props) {
            const d = make(file, props)
            d.open()
            tryCompare(d, "opened", true)
            return d
        }
        function shut(d) { d.close(); tryCompare(d, "visible", false) }

        function test_the_meetings_apps() {
            const p = make("MeetingAppsPane.qml", { th: theme, host: tabs, thread: "19:meeting_a@thread.v2", width: 320, height: 640 })
            p.open()
            waitForRendering(p)
            readable(button(p, "Whiteboard"), ["Whiteboard"], 5, 90)
            const row = around(text(p, "Ask everyone"), i => i.rowWidth !== undefined)
            readable(row, ["Forms", "Ask everyone", "icon star-16-filled", "4.7", " (12 ratings)", "Privacy", "Terms of use", "Permissions"], 8, 80)
            readable(button(row, "Add Forms"), ["Add"])
        }

        function test_the_meet_page() {
            // (Wide: with another font the button's words can be wider than it
            // is in a small window, and its icon lies beside it.)
            const v = make("MeetView.qml", { width: 1200, height: 700, myName: "Ada Lovelace",
                calls: [{ message_id: "1", peer_mri: "8:orgid:b", peer_name: "Bo Diaz", direction: "incoming", state: "accepted", start: "2026-12-23T10:00:00Z", end: "2026-12-23T10:05:00Z" }] })
            waitForRendering(v)
            readable(around(text(v, "Schedule a meeting"), i => i.current !== undefined), ["Schedule a meeting", "icon calendar-ltr-20"])
            readable(around(text(v, "Join with a meeting ID"), i => i.radius !== undefined), ["Join with a meeting ID", "icon number-symbol-square-20"])
        }

        function test_breakout_rooms() {
            const d = opened("AssignRoomsDialog.qml", { rooms: [{ id: "r1", name: "Room 1" }], people: [{ id: "8:orgid:b", name: "Bo Diaz" }] })
            const row = around(text(d.contentItem, "Bo Diaz"), i => i.modelData !== undefined)
            // (On the row, not on its room's button, and then on that.)
            readable(row, ["Bo Diaz", "icon chevron-down-16"], 300)
            shut(d)

            const people = [1, 2, 3, 4, 5, 6].map(i => ({ id: "8:orgid:" + i, name: "OST Test " + i }))
            callBackend.meetingBreakoutJson = JSON.stringify({ thread: "19:meeting_a@thread.v2", rooms: [{ id: "r1", name: "Room 1", participants: [] }], people: people })
            const b = make("BreakoutTab.qml", { thread: "19:meeting_a@thread.v2", width: 900, height: 600 })
            waitForRendering(b)
            compare(faint(text(b, "+2").parent, ["+2"]), "")
        }

        function test_the_device_cart() {
            const d = opened("DeviceCartDialog.qml", { cart: { items: [{ id: "1", name: "Headset", price: 20, quantity: 1 }] } })
            readable(button(d.contentItem, "delete button"), ["icon delete-20"])
            shut(d)
        }

        function test_a_meeting_chats_menu_and_picker() {
            const m = make("MeetingChatOptions.qml", {})
            m.openFor(anchorButton)
            tryCompare(m, "opened", true)
            readable(around(text(m.contentItem, "Allow chat tabs"), i => i.isSwitch !== undefined), ["Allow chat tabs", "icon square-multiple-20"], 60)
            shut(m)
            const p = make("MeetingChatPicker.qml", { people: [{ id: "8:orgid:b", name: "Bo Diaz" }] })
            p.openFor(anchorButton)
            tryCompare(p, "opened", true)
            readable(around(text(p.contentItem, "Bo Diaz"), i => i.modelData !== undefined), ["Bo Diaz"])
            shut(p)
        }

        function test_inviting_and_parked_calls() {
            const d = opened("InviteDialog.qml", { link: "https://example.com/meet" })
            readable(around(text(d.contentItem, "Add participants"), i => i.icon !== undefined), ["Add participants", "icon person-add-16"])
            shut(d)
            const u = opened("UnparkDialog.qml", {})
            readable(button(u.contentItem, "Cancel"), ["Cancel"])
            find(u.contentItem, i => i.cursorPosition !== undefined).text = "12"
            readable(button(u.contentItem, "Pick up"), ["Pick up"])
            shut(u)
        }

        function test_phone_audio() {
            callBackend.mockReturns = ({ phoneNumberCheck: JSON.stringify({ text: "", enabled: false }) })
            const p = make("PhoneAudioDialog.qml", { width: 900, height: 700, phone: { state: "", dial: null, callMe: true } })
            p.view = "callMe"; p.showing = true
            waitForRendering(p)
            readable(around(text(p, "+18055550100"), i => i.modelData !== undefined), ["+18055550100", "Other"])
        }

        function test_a_rooms_remote() {
            const p = make("RoomRemotePane.qml", { width: 320, height: 640, remote: { view: "remote", caps: { meetingControls: ["leaveMeeting"] }, state: {} } })
            waitForRendering(p)
            readable(button(p, "Disconnect room"), ["Disconnect room"])
        }

        function test_the_call_survey() {
            const s = make("CallQualitySurvey.qml", { width: 700, height: 600, page: "issues", rating: 1, ticked: { echo: true },
                survey: { categories: [{ id: "audio", label: "Audio", issues: [{ id: "echo", label: "I heard echo" }], items: [{ id: "echo", label: "I heard echo" }], reasons: [{ id: "echo", label: "I heard echo" }] }] } })
            waitForRendering(s)
            compare(faint(text(s, "I heard echo").parent, ["icon checkmark-12"]), "")
        }

        // A button that shows on a lit row: it lies on the row, not only on
        // its own fill, which is clear while the pointer is elsewhere on it.
        function test_a_button_on_a_lit_row() {
            const v = make("CallsView.qml", { width: 1200, height: 700, contacts: [], people: [],
                calls: [{ message_id: "m1", direction: "outgoing", state: "Accepted", peer_mri: "8:orgid:b", peer_name: "Bo Diaz", start: "2026-12-20T10:00:00Z", end: "2026-12-20T10:01:00Z", participants: [] }] })
            waitForRendering(v)
            readable(find(v, i => i.k !== undefined && i.oneToOne !== undefined), ["Bo Diaz", "icon more-horizontal-20"], 60)
            v.visible = false

            const m = make("MenuPopup.qml", { items: [{ label: "Mark all as read", split: true, splitLabel: "More", submenu: [{ label: "Chats" }] }, { label: "Settings" }] })
            m.parent = anchor
            m.open()
            tryCompare(m, "opened", true)
            const chevron = find(m.contentItem, i => i.name === "chevron-right-16").parent
            readable(chevron, ["icon chevron-right-16"])
            shut(m)
        }

        // A switch (40 x 20, a round knob in it): its knob against it, and
        // it against what it lies on, 3 to 1 (WCAG 1.4.11), as Settings' and
        // Teams' own, on a row the pointer lights as well.
        function test_switches_data() {
            const rows = []
            for (const on of [true, false]) for (const v of [
                    { file: "AccessibilityPane.qml", props: { width: 700, height: 600, showMutedNotice: on } },
                    { file: "BreakoutSettingsDialog.qml", props: { autoMove: on, allowSelect: on, allowReturn: on, limitOn: on } },
                    { file: "CaptionsSettingsMenu.qml", props: { alwaysOn: on, filterProfanity: on } },
                    { file: "MeetingChatOptions.qml", props: { allowTabs: on } }])
                rows.push(Object.assign({ tag: v.file + (on ? ", on" : ", off"), on: on }, v))
            return rows
        }
        function test_switches(row) {
            const v = make(row.file, row.props)
            const popup = v.contentItem !== undefined
            if (popup) { v.parent = anchor; v.open(); tryCompare(v, "opened", true) }
            waitForRendering(top, 200)
            const all = []
            const look = i => { if (!i.visible) return; if (i.width === 40 && i.height === 20 && i.radius === 10 && i.children.length === 1) all.push(i); for (const c of i.children) look(c) }
            look(popup ? v.contentItem : v)
            verify(all.length > 0, "its switches")
            for (const s of all) for (const lit of [false, true]) {
                if (lit) mouseMove(s, 20, 10); else mouseMove(top, top.width - 1, top.height - 1)
                waitForRendering(top, 200)
                let win = s
                while (win.parent) win = win.parent
                const img = grabImage(win), p = s.mapToItem(win, 0, 0), knob = s.children[0], at = (x, y) => img.pixel(Math.round(p.x + x), Math.round(p.y + y))
                const inside = at(knob.x > 10 ? 8 : 32, 10), where = lit ? " under the pointer" : " at rest"
                verify(contrast(at(knob.x + knob.width / 2, 10), inside) >= 3, "its knob" + where)
                // (Its edge, or its fill, against what is above it.)
                verify(Math.max(contrast(at(20, 0), at(20, -3)), contrast(inside, at(20, -3))) >= 3, "the switch" + where)
            }
            if (popup) shut(v)
        }

        // Icons in a slot that stays dark on a lit row.
        function test_an_app_in_the_rails_flyout() {
            const r = make("AppRail.qml", { width: 68, height: 700 })
            r.openFlyout()
            tryVerify(() => r.flyoutRowsForTest().length > 0, 2000, "its rows")
            const row = find(top.Window.window.Overlay.overlay, i => typeof i.warmUp === "function" && !i.entry.tile)
            verify(row, "a row with one of OST's own icons")
            readable(row, ["icon " + (row.entry.icon || "apps-20")], 200)
        }
    }
}
