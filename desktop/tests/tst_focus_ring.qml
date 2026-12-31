// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The keyboard's focus ring (FocusRing.qml, TASK-0857.03): it takes the
// theme from the control's file, and its colour is the theme's text in
// light and in dark. That holds for a ring on its own and for one inside
// the meeting form's inline components (the forward dialog's Close).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    Item {
        id: lone
        width: 40; height: 20
        activeFocusOnTab: true
        Ost.FocusRing { id: loneRing; th: theme }
    }

    Ost.MeetingForm {
        id: form
        anchors.fill: parent
        teamsPage: true
    }

    TestCase {
        name: "FocusRing"
        when: windowShown

        function cleanup() {
            theme.dark = false
        }

        function invite() {
            const at = new Date(Date.now() + 2 * 86400000)
            at.setHours(10, 0, 0, 0)
            return {
                id: "focus-ring", subject: "OST-TEST focus ring", event_type: "singleInstance",
                start_utc: at.toISOString(), end_utc: new Date(at.getTime() + 1800000).toISOString(),
                is_organizer: false, organizer: "Test 4", organizer_address: "t4@example.com",
                response: "notResponded", response_requested: true, is_cancelled: false, attendees: []
            }
        }

        // (The ring among an item's children.)
        function ringOf(item) {
            for (let i = 0; i < item.children.length; i++) {
                const c = item.children[i]
                if (c.th !== undefined && c.border && c.border.width === 2 && c.color.a === 0)
                    return c
            }
            return null
        }

        function test_a_ring_on_its_own_in_light_and_dark() {
            lone.forceActiveFocus(Qt.TabFocusReason)
            verify(loneRing.visible, "shown while its control has the focus")
            compare(String(loneRing.border.color), String(theme.text), "light: the theme's text")
            compare(String(loneRing.border.color), "#242424")
            theme.dark = true
            compare(String(loneRing.border.color), "#ffffff", "dark: the theme's text")
        }

        function test_a_ring_in_the_form_in_light_and_dark() {
            form.openEvent(invite(), false)
            wait(100)
            form.openForwardForTest()
            const d = form.dialogForTest("forwardDialog")
            tryVerify(() => d.opened, 2000, "the forward dialog opens")
            let close = null
            const walk = it => {
                if (!it || close) return
                if (it.Accessible && it.Accessible.name === "Close" && ringOf(it)) close = it
                for (let i = 0; i < it.children.length; i++) walk(it.children[i])
            }
            walk(d.contentItem)
            verify(close, "the forward dialog's Close (DialogClose) with its ring")
            close.forceActiveFocus(Qt.TabFocusReason)
            const ring = ringOf(close)
            verify(ring.visible, "shown")
            compare(String(ring.border.color), "#242424", "light")
            theme.dark = true
            compare(String(ring.border.color), "#ffffff", "dark")
            d.close()
            wait(50)
        }
    }
}
