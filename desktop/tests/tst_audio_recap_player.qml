// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The audio recap player's own signal (TASK-0815): hiding or closing it tells
// the recap window once (dismissed), which drops and destroys it, and the
// player keeps Window's own closing(close) signal: making it prints no
// "Duplicate signal name: invalid override" (qt.qml.invalidOverride), which
// its old `signal closing()` did. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800
    height: 600

    // What AudioRecapPlayer reads from Main.qml's context.
    Ost.Theme { id: theme }
    QtObject {
        id: backend
        signal eventsReply(string id, string json)
        function eventsRequest(kind, tag, json) {}
    }

    Component {
        id: spyComponent
        SignalSpy {}
    }

    TestCase {
        name: "AudioRecapPlayerSignals"
        when: windowShown

        function player() {
            // Made here, not declared above, so its type is loaded inside the
            // test, where a warning fails it.
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/AudioRecapPlayer.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const p = c.createObject(root, { subject: "Recap" })
            verify(p)
            return p
        }

        function test_hiding_tells_the_recap_window_once() {
            failOnWarning(/invalid override/)
            const p = player()
            const dismissed = createTemporaryObject(spyComponent, root, { target: p, signalName: "dismissed" })
            p.show()
            tryVerify(() => p.visible)
            p.hide()
            compare(dismissed.count, 1)
            p.destroy()
        }

        function test_closing_is_windows_own_and_dismisses_once() {
            failOnWarning(/invalid override/)
            const p = player()
            const dismissed = createTemporaryObject(spyComponent, root, { target: p, signalName: "dismissed" })
            const closing = createTemporaryObject(spyComponent, root, { target: p, signalName: "closing" })
            p.show()
            tryVerify(() => p.visible)
            p.close()
            compare(closing.count, 1)
            verify(closing.signalArguments[0][0] !== undefined, "Window's closing carries its close event")
            compare(dismissed.count, 1)
            p.destroy()
        }
    }
}
