// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The New event page's Close (PageCloseGuard.qml, TASK-0740), as Teams
// desktop 26334's New event closes (testpc2, OST Test 2, 2026-12-23): with
// nothing typed it closes at once, with no dialog; with a title typed it
// asks "Discard event" / "Are you sure you want to discard this event?"
// with OK and Cancel; Cancel keeps the form and what was typed, OK closes
// it. A fake page stands in for the WebApp: it answers Close as the page's
// beforeunload would (pageCloseAllowed, or pageLeaveAsked with a request).
Item {
    id: root
    width: 900
    height: 600

    Ost.Theme { id: theme }

    QtObject {
        id: page
        property int closeRequests: 0
        signal pageCloseAllowed()
        signal pageLeaveAsked(var request)
        function requestPageClose() { closeRequests++ }
    }
    Component {
        id: requestComponent
        QtObject {
            property string answer: ""
            function dialogAccept() { answer = "accept" }
            function dialogReject() { answer = "reject" }
        }
    }

    Ost.PageCloseGuard {
        id: guard
        th: theme
        page: page
        answerMs: 200
    }
    SignalSpy { id: closedSpy; target: guard; signalName: "closed" }

    TestCase {
        name: "PageCloseGuard"
        when: windowShown

        function init() {
            guard.reset()
            guard.page = page
            page.closeRequests = 0
            closedSpy.clear()
        }
        function texts(item, out) {
            if (item.text !== undefined && typeof item.text === "string" && item.visible) out.push(item.text)
            for (let i = 0; i < item.children.length; i++) texts(item.children[i], out)
            return out
        }
        function dialogTexts() {
            const d = guard.dialogForTest()
            compare(d.width, 600)
            compare(d.height, 174)
            return texts(d.contentItem, [])
        }

        function test_untouched_closes_at_once() {
            guard.requestClose()
            compare(page.closeRequests, 1)
            page.pageCloseAllowed()
            compare(closedSpy.count, 1)
            verify(!guard.asking)
            verify(!guard.closing)
        }
        function test_typed_asks_discard_event_ok_closes() {
            const req = requestComponent.createObject(root)
            guard.requestClose()
            page.pageLeaveAsked(req)
            tryVerify(() => guard.asking)
            compare(closedSpy.count, 0)
            const t = dialogTexts()
            verify(t.indexOf("Discard event") >= 0, JSON.stringify(t))
            verify(t.indexOf("Are you sure you want to discard this event?") >= 0, JSON.stringify(t))
            verify(t.indexOf("OK") >= 0 && t.indexOf("Cancel") >= 0, JSON.stringify(t))
            guard.okForTest()
            tryVerify(() => !guard.asking)
            compare(req.answer, "accept")
            // (Chromium then lets the page go.)
            page.pageCloseAllowed()
            compare(closedSpy.count, 1)
        }
        function test_cancel_keeps_the_form() {
            const req = requestComponent.createObject(root)
            guard.requestClose()
            page.pageLeaveAsked(req)
            tryVerify(() => guard.asking)
            guard.cancelForTest()
            tryVerify(() => !guard.asking)
            compare(req.answer, "reject")
            verify(!guard.closing)
            // Nothing closes later either.
            wait(400)
            compare(closedSpy.count, 0)
            // Close again asks again.
            guard.requestClose()
            compare(page.closeRequests, 2)
        }
        function test_escape_is_cancel() {
            const req = requestComponent.createObject(root)
            guard.requestClose()
            page.pageLeaveAsked(req)
            tryVerify(() => guard.asking)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !guard.asking)
            compare(req.answer, "reject")
            compare(closedSpy.count, 0)
        }
        function test_a_page_that_never_answers_still_closes() {
            guard.requestClose()
            tryCompare(closedSpy, "count", 1, 2000)
        }
        function test_a_page_asking_on_its_own_stays_quietly() {
            const req = requestComponent.createObject(root)
            page.pageLeaveAsked(req)
            compare(req.answer, "reject")
            verify(!guard.asking)
            compare(closedSpy.count, 0)
        }
        function test_no_page_closes_at_once() {
            guard.page = null
            guard.requestClose()
            compare(closedSpy.count, 1)
        }
        function test_a_second_close_while_asking_is_ignored() {
            const req = requestComponent.createObject(root)
            guard.requestClose()
            page.pageLeaveAsked(req)
            tryVerify(() => guard.asking)
            guard.requestClose()
            compare(page.closeRequests, 1)
            guard.cancelForTest()
            tryVerify(() => !guard.asking)
        }
    }
}
