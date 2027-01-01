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
// In OST's own font, as the app has it: a wider one needs another line of text.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 800
    height: 600

    FontLoader { id: regular; source: "../assets/fonts/OSTSans-Regular.ttf" }
    FontLoader { id: semibold; source: "../assets/fonts/OSTSans-Semibold.ttf" }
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

        function initTestCase() {
            tryCompare(regular, "status", FontLoader.Ready)
            tryCompare(semibold, "status", FontLoader.Ready)
        }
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
            dialog.width = dialog.fullWidth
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

        // Learn more's ring is as wide as its words in the font there is,
        // inside the body: one round the link, or one round each part where
        // the line breaks inside it. (Two texts, as one of them breaks there
        // in some fonts.)
        function test_learn_mores_ring_lies_on_its_words() {
            for (const roam of [false, true]) {
                ask(false, roam, true)
                const stop = part("signOutLearnMore"), body = part("signOutBody")
                const ring = part("signOutLearnMoreRing"), above = part("signOutLearnMoreRingAbove")
                stop.forceActiveFocus()
                verify(ring.visible, "the ring shows")
                words.font = body.font
                const wide = text => { words.text = text; return words.advanceWidth }
                const last = wide(above.visible ? "more" : "Learn more"), first = wide("Learn")
                verify(last > 0 && first > 0, last + " " + first)
                // (Two px of ring on each side.)
                verify(Math.abs(ring.width - 4 - last) < 1, "the ring " + ring.width + ", its words " + last)
                if (above.visible) verify(Math.abs(above.width - 4 - first) < 1, "the ring above " + above.width + ", its word " + first)
                verify(stop.x >= 0 && stop.x + stop.width <= body.width + 0.5, stop.x + " " + stop.width)
                verify(stop.y >= 0 && stop.y + stop.height <= body.height + 0.5, stop.y + " " + body.height)
                cleanup()
            }
        }

        // Where the body's text is the link, found by the Text itself
        // (linkAt), on each line (or on the last `last` lines): [line, x]
        // pairs, every `step` px.
        function linkSpots(body, last, step) {
            const spots = []
            for (let line = last ? Math.max(0, body.lineCount - last) : 0; line < body.lineCount; line++)
                for (let x = 0; x < body.width; x += step || 2)
                    if (body.linkAt(x, (line + 0.5) * body.lineHeight) === "learn-more") spots.push([line, x])
            return spots
        }
        // Whether each of those spots is inside the stop (its place for a
        // screen reader) and inside one of its rings, shown as it has the focus.
        function coversTheLink(lines) {
            const stop = part("signOutLearnMore"), body = part("signOutBody")
            stop.forceActiveFocus()
            const spots = linkSpots(body, 0, 1)
            verify(spots.length > 10, spots.length + " spots")
            const on = new Set(spots.map(s => s[0]))
            compare(on.size, lines, "the link on " + lines + " line(s) at width " + dialog.width)
            // (Its rings: the bordered rectangles in it that show.)
            const rings = Array.from(stop.children).filter(r => r.visible && r.border !== undefined && r.border.width > 0)
            verify(rings.length > 0, "a ring shows")
            for (const [line, x] of spots) {
                const y = (line + 0.5) * body.lineHeight
                const p = body.mapToItem(stop, x, y)
                verify(p.x >= -1 && p.x <= stop.width + 1 && p.y >= 0 && p.y <= stop.height,
                       "link at line " + line + " x " + x + " outside the stop " + stop.x + "," + stop.y + " " + stop.width + "x" + stop.height)
                verify(rings.some(r => { const q = body.mapToItem(r, x, y); return q.x >= 0 && q.x <= r.width && q.y >= 0 && q.y <= r.height }),
                       "link at line " + line + " x " + x + " outside its rings")
            }
            verify(stop.x >= 0 && stop.x + stop.width <= body.width + 0.5, stop.x + " " + stop.width)
            verify(stop.y >= 0 && stop.y + stop.height <= body.height + 0.5, stop.y + " " + body.height)
        }

        // Learn more's stop and ring cover all of its words, on one line
        // and when it wraps ("Learn" ends a line, "more" starts the next;
        // TASK-1261): the dialog's width is chosen for each case from where
        // the Text itself lays the link, whatever fonts the machine has.
        function test_learn_more_s_stop_covers_the_link_wrapped_or_not() {
            ask(false, false, true)
            const body = part("signOutBody")
            let one = 0, two = 0
            for (let w = 1200; w >= 200 && !(one && two); w -= 4) {
                dialog.width = w
                wait(0)
                const spots = linkSpots(body, 2, 4)
                const lines = new Set(spots.map(s => s[0])).size
                if (lines === 1 && !one) one = w
                if (lines === 2 && !two) two = w
            }
            verify(one && two, "widths found: one line " + one + ", two lines " + two)
            dialog.width = one
            wait(0)
            coversTheLink(1)
            dialog.width = two
            wait(0)
            coversTheLink(2)
            dialog.width = dialog.fullWidth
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

        // Teams 26334's own box, read live on 2026-12-31 (OST Test 5): each
        // part's place in it. (Without Add another account: by its styles.)
        function test_the_sizes_are_teams() {
            const at = n => { const p = part(n), q = p.mapToItem(dialog.contentItem, 0, 0); return [q.x, q.y, p.height] }
            ask(false, false, true)
            compare(dialog.width, 500)
            compare(part("signOutBody").lineCount, 2)
            compare(part("signOutTip").lineCount, 2)
            compare(at("signOutTitle"), [24, 24, 32])
            compare(at("signOutBody"), [22, 76, 40])
            compare(at("signOutTip"), [22, 136.5, 40])
            compare(at("signOutAddAccount").slice(1), [197, 32])
            compare(at("signOutCancel").slice(1), [197, 32])
            const last = part("signOutConfirm")
            compare(last.mapToItem(dialog.contentItem, last.width, last.height), Qt.point(476, 229))
            compare(dialog.height, 253)
            cleanup()
            ask(true, false, true)
            compare(part("signOutBody").lineCount, 2)
            compare([dialog.width, dialog.height], [500, 224])
            compare(at("signOutTitle"), [32, 27, 32])
            compare(at("signOutBody").slice(0, 2), [30, 85])
            compare(last.mapToItem(dialog.contentItem, last.width, last.height), Qt.point(468, 192))
        }

        // Long words (another language): the three buttons never lie over
        // each other, and all of them stay inside the box.
        function test_long_buttons_get_a_line_of_their_own() {
            ask(false, false, true)
            const add = part("signOutAddAccount"), cancel = part("signOutCancel"), out = part("signOutConfirm")
            const place = p => p.mapToItem(dialog.contentItem, 0, 0)
            verify(place(add).x + add.width + 8 <= place(cancel).x, "side by side in English")
            compare(place(add).y, place(cancel).y)
            const label = add.label
            try {
                add.label = "Ein weiteres Konto hinzufügen und verwenden"
                compare(place(cancel).y, place(add).y + 40)
                compare(dialog.height, place(out).y + out.height + 24)
                verify(place(add).x + add.width <= dialog.width - 24, "inside the box: " + (place(add).x + add.width))
            } finally { add.label = label }
            compare(place(cancel).y, place(add).y)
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
