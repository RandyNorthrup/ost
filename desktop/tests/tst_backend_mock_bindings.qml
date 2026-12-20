// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop

// A binding that calls a backend stand-in's method (TASK-0923): it's evaluated
// once, and neither another call, nor a test resetting mockCalls, re-runs it.
// (Recording a call used to notify every binding that had made one: they
// re-ran each other without end, and a ChannelPosts test never got to its
// first line.) Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 200
    height: 100

    Backend { id: backend }
    ChatBackend { id: chatBackend }

    // How often each binding ran, in a plain object changed in place (it
    // notifies nothing itself).
    readonly property var evals: ({ a: 0, b: 0, c: 0 })
    QtObject {
        id: callers
        readonly property string a: { root.evals.a++; return backend.ecsSetting("messaging", "a") }
        readonly property string b: { root.evals.b++; return backend.ecsSetting("messaging", "b") }
        readonly property string c: { root.evals.c++; return chatBackend.currentChatId + backend.ecsSetting("channels", "c") }
    }

    TestCase {
        name: "BackendMockBindings"
        when: windowShown

        function ran() { return [root.evals.a, root.evals.b, root.evals.c] }

        // (Before any test function: as the bindings left things when made.)
        function initTestCase() {
            compare([callers.a, callers.b, callers.c], ["", "", ""])
            compare(ran(), [1, 1, 1])
            compare(backend.mockCalls, [["ecsSetting", "messaging", "a"], ["ecsSetting", "messaging", "b"], ["ecsSetting", "channels", "c"]])
        }

        function test_calls_and_a_reset_re_run_no_binding() {
            const before = ran()
            backend.ecsSetting("messaging", "x")
            backend.mockCalls = []
            backend.ecsSetting("messaging", "y")
            wait(0)
            compare(ran(), before)
            compare(backend.mockCalls, [["ecsSetting", "messaging", "y"]])
        }

        function test_a_new_return_value_re_runs_them_once() {
            const before = ran()
            backend.mockReturns = ({ ecsSetting: "v" })
            compare([callers.a, callers.b, callers.c], ["v", "v", "v"])
            compare(ran(), before.map(n => n + 1))
            backend.mockReturns = ({})
        }
    }
}
