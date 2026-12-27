// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Keyboard shortcuts' "Calls while you use another app" (TASK-1100): each
// global call key's row shows the key the desktop really has for it, or
// "Not assigned"; Assign, by mouse and by keyboard, asks for the desktop's
// settings where its portal can open them (version 2 on), and else a
// sentence says where to go. Nothing opens or shows by itself, and the rows
// for OST's own windows keep their keys. What the desktop answered
// (CallBackend.globalShortcutsJson) is global_shortcuts_fixture_tests.rs's.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000; height: 700

    Ost.Theme { id: theme }
    QtObject { id: window; property string shortcutProfile: "default"; property var appTheme: theme }
    CallBackend { id: callBackend }
    Component.onCompleted: Backends.call = callBackend

    Component { id: shortcutsComponent; Ost.KeyboardShortcuts { } }

    readonly property var ids: ["accept-audio", "accept-video", "decline", "sharing-toolbar", "join-from-toast", "chat-from-toast"]
    readonly property string byHand: "To assign these keys, go to System Settings → Keyboard → Shortcuts → OST."

    TestCase {
        name: "CallKeysAssigned"
        when: windowShown
        property var ks: null

        function init() {
            // (Icons come from the app's image provider, which a test has none of.)
            failOnWarning(/TypeError|ReferenceError|Unable to assign|Cannot read|binding loop|Binding loop/)
            top.width = 1000; top.height = 700
            callBackend.mockCalls = []
            callBackend.globalShortcutsJson = ""
        }
        function cleanup() { if (ks) ks.close(); ks = null }

        /// What the desktop answered: `status` over a version 2 KDE portal's.
        function answer(status) {
            callBackend.globalShortcutsJson = JSON.stringify(Object.assign({ state: "bound", version: 2, keys: {}, assign_failed: false, kde: true }, status))
        }
        function open() {
            ks = createTemporaryObject(shortcutsComponent, top)
            verify(ks)
            ks.open()
            tryCompare(ks, "opened", true)
        }
        function all(item, pred, out) {
            out = out || []
            if (!item || !item.visible) return out
            if (pred(item)) out.push(item)
            for (let i = 0; i < item.children.length; ++i) all(item.children[i], pred, out)
            return out
        }
        /// The accessible names of the section's six rows, as shown.
        function rows() {
            return all(ks.contentItem, i => !!i.modelData && i.modelData.length === 3 && i.modelData[1] === "")
        }
        function names() { return rows().map(i => i.Accessible.name) }
        function assignButton() { return all(ks.contentItem, i => i.Accessible.role === Accessible.Button && i.Accessible.name === "Assign")[0] || null }
        function says(text) { return all(ks.contentItem, i => i.text === text && i.Accessible.name === text).length === 1 }
        function asked() { return callBackend.mockCalls.filter(c => c[0] === "assignGlobalShortcuts").length }

        function test_each_key_shows_what_is_assigned_or_that_none_is() {
            answer({ keys: { "decline": "Meta+D", "accept-audio": "Ctrl+Shift+S" } })
            open()
            compare(names(), ["Accept audio call: Ctrl+Shift+S", "Accept video call: Not assigned", "Decline call: Meta+D",
                "Go to the sharing toolbar: Not assigned", "Join meeting from meeting started notification: Not assigned",
                "Open meeting chat from meeting started notification: Not assigned"])
            // Drawn so too, and the keys in OST's windows are as they were.
            compare(all(ks.contentItem, i => i.text === "Not assigned").length, 4)
            compare(all(ks.contentItem, i => i.text === "Meta + D").length, 1)
            compare(all(ks.contentItem, i => i.Accessible.name === "Decline call: Ctrl+Shift+D").length, 1)
        }

        // Assigned in the desktop's settings while the list is open (in a
        // call or not), and taken away again.
        function test_a_key_assigned_meanwhile_shows_at_once() {
            answer({})
            callBackend.callState = "connected"
            open()
            const button = assignButton()
            button.forceActiveFocus()
            compare(names()[2], "Decline call: Not assigned")
            answer({ keys: { "decline": "F9" } })
            compare(names()[2], "Decline call: F9")
            verify(button.activeFocus, "Assign keeps the keyboard")
            answer({})
            compare(names()[2], "Decline call: Not assigned")
            callBackend.callState = ""
        }

        function test_assign_by_mouse_and_keyboard() {
            answer({})
            open()
            compare(asked(), 0, "nothing opens by itself")
            const button = assignButton()
            verify(button)
            // Tab reaches it, scrolled into sight.
            for (let i = 0; i < 12 && !button.activeFocus; ++i) keyClick(Qt.Key_Tab)
            verify(button.activeFocus, "Tab reaches Assign")
            const at = button.mapToItem(top, 0, 0)
            verify(at.y > 0 && at.y + button.height < top.height, "in sight")
            keyClick(Qt.Key_Space)
            compare(asked(), 1)
            keyClick(Qt.Key_Return)
            compare(asked(), 2)
            mouseClick(button)
            compare(asked(), 3)
            compare(button.Accessible.description, "You assign these keys in your desktop's settings.")
        }

        function test_version_1_says_where_instead() {
            answer({ version: 1 })
            open()
            compare(assignButton(), null)
            verify(says(top.byHand))
            answer({ version: 1, kde: false })
            verify(says("To assign these keys, go to the keyboard shortcuts in your desktop's settings."))
            answer({ version: 1, state: "refused" })
            verify(says(top.byHand + " OST uses them the next time it starts."))
        }

        function test_no_portal_no_answer_and_a_closed_dialog() {
            open()
            const waiting = "Your desktop hasn't answered yet. Until it does, the call keys work in OST's windows only."
            verify(says(waiting), "before anything was asked")
            answer({ state: "asking", version: 1 })
            verify(says(waiting))
            compare(assignButton(), null)
            answer({ state: "asking" })
            mouseClick(assignButton())
            compare(asked(), 0, "off until the desktop answered")
            answer({ state: "none", version: 1 })
            verify(says("Your desktop has no keys that work while you use another app. In OST's windows, the call keys work."))
            compare(assignButton(), null)
            compare(names().filter(n => n.endsWith(": Not assigned")).length, 6)
            // The person closed the desktop's dialog: Assign brings it back.
            answer({ state: "refused" })
            verify(says("Your desktop didn't give OST these keys. Assign asks it again."))
            mouseClick(assignButton().parent, 1, 1)
            compare(asked(), 0)
            assignButton().clicked()
            compare(asked(), 1)
        }

        // Assign after a refusal: it's off while the desktop is asked again,
        // and has the keyboard back once it answered.
        function test_assign_keeps_the_keyboard_over_an_answer() {
            answer({ state: "refused" })
            open()
            const button = assignButton()
            button.forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(asked(), 1)
            answer({ state: "asking" })
            keyClick(Qt.Key_Space)
            compare(asked(), 1)
            answer({})
            verify(button.activeFocus)
        }

        function test_settings_that_did_not_open_say_where_to_go() {
            answer({ assign_failed: true })
            open()
            verify(says("Your desktop didn't open its settings. " + top.byHand))
            verify(assignButton(), "and can be tried again")
        }

        function test_the_filter_finds_them() {
            answer({ keys: { "decline": "Meta+D" } })
            open()
            for (const c of "meta") keyClick(c)
            compare(names(), ["Decline call: Meta+D"])
        }

        // A small window: one row under the other, each name and key whole
        // and inside the dialog, the list scrolled by the keyboard.
        function test_small_window() {
            top.width = 400; top.height = 420
            answer({ keys: { "decline": "Press <Control><Shift>D or <Super>D" } })
            open()
            const button = assignButton()
            button.forceActiveFocus()
            const six = rows()
            compare(six.length, 6)
            for (let i = 0; i < 6; ++i) {
                const r = six[i], at = r.mapToItem(ks.contentItem, 0, 0)
                verify(at.x >= 0 && at.x + r.width <= ks.width, "row " + i + " inside the dialog")
                // (Placed at the next polish.)
                if (i) tryVerify(() => r.y >= six[i - 1].y + six[i - 1].height, 5000, "row " + i + " below the one before")
                const label = all(r, t => t.text === r.modelData[0])[0]
                verify(!label.truncated, r.modelData[0] + " is whole")
                verify(label.height <= r.height, r.modelData[0] + " fits its row")
            }
            const at = button.mapToItem(ks.contentItem, 0, 0)
            verify(at.x >= 0 && at.x + button.width <= ks.width, "Assign inside the dialog")
            const y = () => six[5].mapToItem(ks.contentItem, 0, 0).y + six[5].height
            for (let i = 0; i < 20 && y() > ks.height; ++i) keyClick(Qt.Key_Down)
            verify(y() <= ks.height, "Down brings the last row into sight")
        }
    }
}
