// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Teams' sign-out question (SignOutDialog.qml, TASK-1212): its words by the
// call and by whether drafts roam; Add another account and the tip only out
// of a call and where allowed; Sign out has the focus, Tab goes Learn more,
// Add another account, Cancel, Sign out; Escape and Cancel sign nobody out.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 800
    height: 600

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    Ost.SignOutDialog {
        id: dialog
        th: theme
        property var heard: []
        onConfirmed: heard.push("confirmed")
        onCancelled: heard.push("cancelled")
        onAddAccount: heard.push("addAccount")
        onLearnMore: link => heard.push("learnMore " + link)
    }

    TextMetrics { id: words }

    TestCase {
        name: "SignOutDialog"
        when: windowShown

        function part(name, item) {
            const at = item || dialog.contentItem
            if (at.objectName === name) return at
            for (let i = 0; i < at.children.length; i++) {
                const r = part(name, at.children[i])
                if (r) return r
            }
            return null
        }
        function ask(inCall, roam, allowed) {
            dialog.callState = inCall ? "connected" : ""
            dialog.heldCallsJson = ""
            dialog.draftsRoam = roam
            dialog.addAccountAllowed = allowed
            dialog.heard = []
            dialog.ask()
            tryCompare(dialog, "opened", true)
        }
        function cleanup() {
            if (dialog.opened) dialog.close()
            tryCompare(dialog, "opened", false)
            dialog.callState = ""
            dialog.heldCallsJson = ""
        }

        function test_the_words_by_the_call_and_the_drafts() {
            const rows = [
                [false, false, "Sign out of OST", "We'll sign you out and remove any offline data, including message drafts."],
                [false, true, "Sign out of OST", "We'll sign you out and remove any offline data."],
                [true, false, "End call and sign out?", "We'll end your current call or meeting, sign you out, and remove any offline data, including message drafts."],
                [true, true, "End call and sign out?", "We'll end your current call or meeting, sign you out, and remove any offline data."],
            ]
            for (const [call, roam, title, body] of rows) {
                ask(call, roam, true)
                compare(part("signOutTitle").text, title)
                compare(dialog.body, body)
                verify(part("signOutBody").text.indexOf(">Learn more</a>") > 0, part("signOutBody").text)
                compare(part("signOutTitle").Accessible.role, Accessible.Heading)
                cleanup()
            }
        }

        // In a call as Teams counts it (its checkUserActivity): a lobby or
        // connected call, or one on hold even when no call is current; not
        // one still being set up, nor an incoming one only ringing.
        function test_what_counts_as_a_call() {
            const held = '[{"name":"A held call","since":1}]'
            const rows = [
                ["", "", false], ["ringing", "", false], ["calling", "", false], ["connecting", "", false],
                ["parked", "", false], ["ended", "", false], ["lobby", "", true], ["connected", "", true],
                ["", held, true], ["ended", held, true], ["ringing", held, true],
            ]
            for (const [state, calls, inCall] of rows) {
                ask(false, false, true)
                dialog.callState = state
                dialog.heldCallsJson = calls
                const what = "state '" + state + "', held '" + calls + "'"
                compare(dialog.inCall, inCall, what)
                compare(part("signOutTitle").text, inCall ? "End call and sign out?" : "Sign out of OST", what)
                compare(part("signOutAddAccount").visible, !inCall, what)
                cleanup()
            }
        }

        // A call taken or ended while the question is open: its words and
        // Add another account follow at once.
        function test_a_call_taken_while_it_is_open_changes_its_words() {
            ask(false, true, true)
            compare(part("signOutTitle").text, "Sign out of OST")
            verify(part("signOutAddAccount").visible)
            dialog.callState = "ringing"
            compare(part("signOutTitle").text, "Sign out of OST", "only ringing")
            dialog.callState = "connected"
            compare(part("signOutTitle").text, "End call and sign out?")
            compare(dialog.body, "We'll end your current call or meeting, sign you out, and remove any offline data.")
            verify(!part("signOutAddAccount").visible, "no Add another account in a call")
            verify(!part("signOutTip").visible)
            dialog.callState = "ended"
            compare(part("signOutTitle").text, "Sign out of OST")
            verify(part("signOutAddAccount").visible)
            verify(dialog.opened, "still asking")
        }

        function test_add_another_account_only_out_of_a_call_and_where_allowed() {
            for (const [call, allowed, shown] of [[false, true, true], [true, true, false], [false, false, false]]) {
                ask(call, false, allowed)
                compare(part("signOutAddAccount").visible, shown, "call " + call + ", allowed " + allowed)
                compare(part("signOutTip").visible, shown)
                cleanup()
            }
            ask(false, false, true)
            mouseClick(part("signOutAddAccount"))
            tryCompare(dialog, "opened", false)
            compare(dialog.heard, ["addAccount"])
        }

        function test_sign_out_has_the_focus_and_tab_goes_in_teams_order() {
            ask(false, false, true)
            tryVerify(() => part("signOutConfirm").activeFocus, 2000, "Sign out first")
            const order = ["signOutLearnMore", "signOutAddAccount", "signOutCancel", "signOutConfirm"]
            for (const name of order) {
                keyClick(Qt.Key_Tab)
                verify(part(name).activeFocus, name)
            }
            for (const [name, label] of [["signOutLearnMore", "Learn more"], ["signOutAddAccount", "Add another account"],
                                         ["signOutCancel", "Cancel"], ["signOutConfirm", "Sign out"]])
                compare(part(name).Accessible.name, label)
            compare(part("signOutLearnMore").Accessible.role, Accessible.Link)
            compare(part("signOutConfirm").Accessible.role, Accessible.Button)
        }

        // Learn more's ring sits on the link's words: the body's last line, at
        // its end. As wide as they are in the font there is; where the line
        // breaks inside the link, as wide as its last word, from the line's
        // start. (Two texts, as one of them breaks there in some fonts.)
        function test_learn_mores_ring_lies_on_its_words() {
            for (const roam of [false, true]) {
                ask(false, roam, true)
                const stop = part("signOutLearnMore"), body = part("signOutBody")
                words.font = body.font
                const wide = text => { words.text = text; return words.advanceWidth }
                const whole = wide("Learn more"), last = wide("more")
                verify(whole > last && last > 0, whole + " " + last)
                verify(Math.abs(stop.width - whole) < 1 || stop.x === 0 && Math.abs(stop.width - last) < 1,
                       "at " + stop.x + ", " + stop.width + " wide; the link " + whole + ", its last word " + last)
                verify(stop.x + stop.width <= body.width + 0.5, stop.x + " " + stop.width)
                verify(stop.y >= 0 && stop.y + stop.height <= body.height + 0.5, stop.y + " " + body.height)
                cleanup()
            }
        }

        function test_enter_on_sign_out_signs_out() {
            ask(false, false, true)
            tryVerify(() => part("signOutConfirm").activeFocus, 2000)
            keyClick(Qt.Key_Return)
            tryCompare(dialog, "opened", false)
            compare(dialog.heard, ["confirmed"])
        }

        function test_escape_and_cancel_sign_nobody_out() {
            ask(false, false, true)
            keyClick(Qt.Key_Escape)
            tryCompare(dialog, "opened", false)
            compare(dialog.heard, ["cancelled"])
            ask(true, false, true)
            mouseClick(part("signOutCancel"))
            tryCompare(dialog, "opened", false)
            compare(dialog.heard, ["cancelled"])
        }

        function test_learn_more_opens_teams_link_and_stays() {
            ask(false, false, true)
            dialog.learnMoreLink = "https://go.microsoft.com/fwlink/?linkid=2163993"
            part("signOutLearnMore").forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(dialog.heard, ["learnMore https://go.microsoft.com/fwlink/?linkid=2163993"])
            verify(dialog.opened, "the question stays")
        }
    }
}
