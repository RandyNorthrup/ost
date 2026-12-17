// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The open chat's messages couldn't load (issue #671): the pane says why,
// counts down to the automatic retry and offers Retry; in the middle of an
// empty pane, a bar over a kept timeline. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800
    height: 600

    Ost.Theme { id: theme }

    Ost.MessagesLoadError {
        id: notice
        th: theme
        anchors.fill: parent
        error: ""
        retryAt: 0
    }

    SignalSpy { id: retried; target: notice; signalName: "retry" }

    TestCase {
        name: "MessagesLoadError"
        when: windowShown

        function texts(item, out) {
            out = out || []
            if (item.text !== undefined && item.font !== undefined && item.visible && String(item.text).length)
                out.push(String(item.text))
            for (let i = 0; i < item.children.length; i++)
                texts(item.children[i], out)
            return out
        }
        function find(item, name) {
            if (item.Accessible && item.Accessible.name === name && item.visible && item.width > 0)
                return item
            for (let i = 0; i < item.children.length; i++) {
                const f = find(item.children[i], name)
                if (f)
                    return f
            }
            return null
        }

        function init() {
            notice.error = ""
            notice.retryAt = 0
            notice.overMessages = false
            retried.clear()
        }

        function test_hiddenWithoutAnError() {
            verify(!notice.visible)
        }

        function test_emptyPaneSaysWhyAndWhen() {
            notice.error = "throttled by the service (it asked to wait 90 s)"
            notice.retryAt = Date.now() + 90500
            tryVerify(() => texts(notice).some(t => t === qsTr("Couldn't load messages")))
            const all = texts(notice).join("\n")
            verify(all.indexOf("throttled by the service") >= 0, all)
            verify(/Trying again in 1:3\d/.test(all), all)
            const retry = find(notice, qsTr("Retry"))
            verify(retry, "Retry")
            mouseClick(retry)
            compare(retried.count, 1)
        }

        function test_aBarOverAKeptTimeline() {
            notice.overMessages = true
            notice.error = "timed out"
            notice.retryAt = Date.now() + 5200
            tryVerify(() => texts(notice).some(t => t.indexOf(qsTr("Couldn't refresh this chat: %1").arg("timed out")) === 0))
            verify(!texts(notice).some(t => t === qsTr("Couldn't load messages")), "not the empty pane's text")
            const all = texts(notice).join("\n")
            verify(/Trying again in [56] s/.test(all), all)
            mouseClick(find(notice, qsTr("Retry")))
            compare(retried.count, 1)
        }
    }
}
