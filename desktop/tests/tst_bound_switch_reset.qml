// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Hand-made switches and check controls bound to a stored value (TASK-1265):
// flipping one must show at once while the caller's stored value hasn't
// changed, yet leaving without saving and coming back must show the stored
// value again, and Save / Send must send what is shown.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({
            smartReplyFeedbackCategories: JSON.stringify(["Not relevant", "Too formal"]),
            feedbackRepo: "RandyNorthrup/ost",
            linkHref: ""
        })
    }
    SettingsBackend {
        id: settingsBackend
        property var store: ({})
        mockReturns: ({
            setting: name => settingsBackend.store[name] || "",
            setSetting: (name, value) => { settingsBackend.store[name] = value }
        })
    }
    CallBackend {
        id: callBackend
        mockReturns: ({
            videoDevices: JSON.stringify({ devices: [{ path: "/dev/video0", name: "Cam" }], current: "/dev/video0" }),
            contentCameraOpen: false,
            contentCameraState: ""
        })
    }
    Component.onCompleted: {
        Backends.core = backend
        Backends.settings = settingsBackend
        Backends.call = callBackend
    }

    Item { id: anchorStub; x: 400; y: 500; width: 32; height: 32 }

    Component {
        id: breakoutPaneComp
        Ost.BreakoutRoomsPane {
            width: 360; height: 640
            rooms: [{ name: "Room 1", thread: "r1", open: false, invitees: ["u1"] }]
            people: [{ id: "u1", name: "Alex", role: "presenter", guest: false }]
            settings: ({ allow_select: false, allow_return: false, auto_move: true, room_duration: 0, managers: [] })
            property var savedPayloads: []
            onSaveSettings: s => savedPayloads.push(s)
        }
    }

    Component {
        id: breakoutDialogComp
        Ost.BreakoutSettingsDialog {
            settings: ({ allow_select: false, allow_return: false, auto_move: true, room_duration: 0, managers: [] })
            presenters: [{ id: "u1", name: "Alex" }]
            property var savedPayloads: []
            onSaved: s => savedPayloads.push(s)
        }
    }

    Component {
        id: feedbackComp
        Ost.SmartReplyFeedback {
            kinds: ["reply"]
            property var submittedPayloads: []
            onSubmitted: (categories, comment, attach) => submittedPayloads.push({
                categories: categories.slice(), comment: comment, attach: attach
            })
        }
    }

    Component {
        id: contentCamComp
        Ost.ContentCameraDialog { }
    }

    Component {
        id: cardComp
        Ost.AdaptiveCard {
            cardWidth: 400
            content: ({
                type: "AdaptiveCard",
                body: [
                    { type: "Input.Toggle", id: "agree", title: "I agree", value: "false" },
                    { type: "Input.Toggle", title: "Local only", value: "false" }
                ]
            })
        }
    }

    TestCase {
        name: "BoundSwitchReset"
        when: windowShown

        function init() {
            failOnWarning(/ReferenceError|TypeError|is not defined|Cannot read|Cannot assign|Binding loop/)
            settingsBackend.store = ({})
            settingsBackend.mockCalls = []
            backend.mockCalls = []
            callBackend.mockCalls = []
        }

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            const kids = item.children || []
            for (let i = 0; i < kids.length; i++) {
                const hit = find(kids[i], pred)
                if (hit) return hit
            }
            return null
        }

        function findByAccessible(rootItem, role, name) {
            return find(rootItem, i => i.visible && i.Accessible.role === role && i.Accessible.name === name)
        }

        function test_breakout_rooms_pane_switch_resets_and_saves_what_is_shown() {
            const pane = createTemporaryObject(breakoutPaneComp, top)
            verify(pane)
            waitForRendering(pane)

            // Open Settings via the Rooms settings toolbar button.
            const openBtn = findByAccessible(pane, Accessible.Button, "Rooms settings")
            verify(openBtn, "Rooms settings button")
            mouseClick(openBtn)
            compare(pane.view, "settings")

            const limitSw = findByAccessible(pane, Accessible.CheckBox, "Set a time limit")
            const chooseSw = findByAccessible(pane, Accessible.CheckBox, "Let people choose their own rooms")
            verify(limitSw, "time limit switch")
            verify(chooseSw, "choose rooms switch")
            compare(limitSw.checked, false)
            compare(chooseSw.checked, false)

            // Flip both switches: the flip must be seen at once while pane.settings is still unchanged.
            mouseClick(limitSw)
            mouseClick(chooseSw)
            compare(limitSw.checked, true, "limit switch flips at once")
            compare(chooseSw.checked, true, "repeater switch flips at once")
            compare(pane.settings.room_duration, 0, "caller settings unchanged before Save")
            compare(pane.settings.allow_select, false, "caller settings unchanged before Save")

            // Leave Settings via Back without saving, then open Settings again.
            const backBtn = findByAccessible(pane, Accessible.Button, "Back to breakout rooms panel")
            verify(backBtn, "Back button")
            mouseClick(backBtn)
            compare(pane.view, "manage")
            mouseClick(openBtn)
            compare(pane.view, "settings")

            // Both switches must show the stored value again, not the unsaved flip.
            compare(limitSw.checked, false, "time limit switch shows stored value after Back + reopen")
            compare(chooseSw.checked, false, "choose rooms switch shows stored value after Back + reopen")

            // Save must send what the switches show.
            const saveBtn = findByAccessible(pane, Accessible.Button, "Save")
            verify(saveBtn, "Save button")
            mouseClick(saveBtn)
            compare(pane.savedPayloads.length, 1)
            compare(pane.savedPayloads[0].room_duration, 0)
            compare(pane.savedPayloads[0].allow_select, false)
        }

        function test_breakout_settings_dialog_switch_resets_and_saves_what_is_shown() {
            const dlg = createTemporaryObject(breakoutDialogComp, top)
            verify(dlg)
            dlg.show()
            tryCompare(dlg, "opened", true)

            const limitSw = findByAccessible(dlg.contentItem, Accessible.CheckBox, "Set a time limit")
            const chooseSw = findByAccessible(dlg.contentItem, Accessible.CheckBox, "Let people choose their own rooms")
            verify(limitSw, "dialog time limit switch")
            verify(chooseSw, "dialog choose rooms switch")
            compare(limitSw.checked, false)
            compare(chooseSw.checked, false)

            // Flip both switches: seen at once while dlg.settings hasn't changed.
            mouseClick(limitSw)
            mouseClick(chooseSw)
            compare(limitSw.checked, true, "dialog limit switch flips at once")
            compare(chooseSw.checked, true, "dialog repeater switch flips at once")

            // Close without saving, then open again.
            const closeBtn = findByAccessible(dlg.contentItem, Accessible.Button, "Close")
            verify(closeBtn, "Close button")
            mouseClick(closeBtn)
            tryCompare(dlg, "opened", false)
            dlg.show()
            tryCompare(dlg, "opened", true)

            compare(limitSw.checked, false, "dialog time limit switch shows stored value on reopen")
            compare(chooseSw.checked, false, "dialog choose rooms switch shows stored value on reopen")

            const saveBtn = findByAccessible(dlg.contentItem, Accessible.Button, "Save")
            verify(saveBtn, "Save button")
            mouseClick(saveBtn)
            compare(dlg.savedPayloads.length, 1)
            compare(dlg.savedPayloads[0].room_duration, 0)
            compare(dlg.savedPayloads[0].allow_select, false)
        }

        function test_smart_reply_feedback_checks_reset_on_reopen_and_attach_flips() {
            const pop = createTemporaryObject(feedbackComp, top)
            verify(pop)
            pop.openFor(anchorStub)
            tryCompare(pop, "opened", true)
            waitForRendering(pop.contentItem)

            const cat1 = findByAccessible(pop.contentItem, Accessible.CheckBox, "Not relevant")
            const cat2 = findByAccessible(pop.contentItem, Accessible.CheckBox, "Too formal")
            const attach = find(pop.contentItem, i => i.visible && i.Accessible.role === Accessible.CheckBox && i.Accessible.name.indexOf("Attach my last message") === 0)
            verify(cat1, "first category checkbox")
            verify(cat2, "second category checkbox")
            verify(attach, "attach checkbox")

            // Flip both a bound category box and the attach box: both must flip at once.
            mouseClick(cat1)
            mouseClick(attach)
            compare(cat1.checked, true, "category checkbox flips at once")
            compare(attach.checked, true, "attach checkbox flips at once")

            // Close without sending and open again.
            pop.close()
            tryCompare(pop, "opened", false)
            pop.openFor(anchorStub)
            tryCompare(pop, "opened", true)
            waitForRendering(pop.contentItem)

            compare(cat1.checked, false, "category checkbox shows reset state on reopen")
            compare(attach.checked, false, "attach checkbox shows reset state on reopen")

            // Pick the second category and attach, then Send: only what is shown goes out.
            mouseClick(cat2)
            mouseClick(attach)
            compare(cat2.checked, true)
            compare(attach.checked, true)
            const sendBtn = findByAccessible(pop.contentItem, Accessible.Button, "Send")
            verify(sendBtn, "Send button")
            mouseClick(sendBtn)
            compare(pop.submittedPayloads.length, 1)
            compare(pop.submittedPayloads[0].categories, ["Too formal"])
            compare(pop.submittedPayloads[0].attach, true)
        }

        function test_content_camera_dont_show_resets_across_types() {
            const dlg = createTemporaryObject(contentCamComp, top)
            verify(dlg)
            dlg.openFor("whiteboard")
            tryCompare(dlg, "opened", true)

            const box = findByAccessible(dlg.contentItem, Accessible.CheckBox, "Don't show again")
            verify(box, "Don't show again checkbox")
            compare(box.checked, false)

            // Tick for whiteboard: flip must be seen at once while info view stays open.
            mouseClick(box)
            compare(box.checked, true, "dontShow flips at once")
            verify(dlg.infoView, "info view stays open until Got it")
            compare(settingsBackend.store["tmp.dont-show-again-whiteboard"], "false")

            // Close and open for document, whose stored setting is still unset (show).
            dlg.close()
            tryCompare(dlg, "opened", false)
            dlg.openFor("document")
            tryCompare(dlg, "opened", true)
            compare(box.checked, false, "document starts unchecked matching its stored value")
        }

        function test_adaptive_card_toggle_follows_values_and_flips_without_id() {
            const card = createTemporaryObject(cardComp, top)
            verify(card)
            waitForRendering(card)

            const keyed = findByAccessible(card, Accessible.CheckBox, "I agree")
            const unkeyed = findByAccessible(card, Accessible.CheckBox, "Local only")
            verify(keyed, "keyed toggle")
            verify(unkeyed, "unkeyed toggle")
            compare(keyed.on, false)
            compare(unkeyed.on, false)

            // Both flip at once even though card.content / e.value never changes.
            mouseClick(keyed)
            mouseClick(unkeyed)
            compare(keyed.on, true, "keyed toggle flips at once")
            compare(card.values.agree, "true")
            compare(unkeyed.on, true, "unkeyed toggle flips at once without id")

            // Clearing card.values must immediately restore the keyed toggle to its default.
            card.values = ({})
            compare(keyed.on, false, "keyed toggle follows card.values reset")
        }
    }
}
