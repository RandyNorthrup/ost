// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "../qml/rc_eval.mjs" as RcEval

// The harness's remote-control js command (desktop/qml/rc_eval.mjs,
// HarnessTimers.qml, TASK-0916): the object it makes runs its expression
// exactly once, even when the expression writes what it reads (as a binding
// it re-ran: "rc-js: Binding loop detected"), and gives its value as JSON.
// evalOnce does what HarnessTimers does. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    property int hits: 0
    property int seen: 0
    property string page: ""

    // As HarnessTimers.qml's js command: made in this file's context (its expression runs once,
    // when the object is made), its result read, destroyed unless the expression
    // makes something. A thrown error comes back as one.
    function evalOnce(expr) {
        const o = Qt.createQmlObject(RcEval.source(expr), root, "rc-js")
        const r = RcEval.result(o.objectName)
        if (!RcEval.makes(expr)) o.destroy()
        if (r.error) throw new Error(r.text)
        return r.text
    }

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    TestCase {
        name: "RcEval"
        when: windowShown

        // (TASK-1370: with the object it was made in destroyed, the menu opened with no rows.)
        function test_what_it_makes_goes_on_working() {
            const url = Qt.resolvedUrl("../qml/look.qml")
            compare(root.evalOnce("!!Qt.createQmlObject(\"import QtQuick; Item { objectName: 'made'; property alias menu: m; property int twice: 2 * width; function three() { return 3 }"
                    + " MenuPopup { id: m; items: [{ label: 'One' }, { label: 'Two' }] } }\", root, '" + url + "')"), "true")
            wait(100)
            const made = findChild(root, "made")
            made.width = 21
            compare(made.twice, 42, "a binding")
            compare(made.three(), 3, "a function")
            made.menu.open()
            tryVerify(() => made.menu.opened)
            verify(made.menu.rowsMade, "the menu's rows")
            made.menu.close()
            made.destroy()
        }

        function test_a_side_effect_runs_once() {
            root.hits = 0
            // (Reads and writes root.hits: as a binding, each write made it run again.)
            compare(root.evalOnce("(root.hits = root.hits + 1, root.hits)"), "1")
            wait(100)
            compare(root.hits, 1)
            // An assignment that changes what it read, as the harness's page switches do.
            root.page = "a"
            compare(root.evalOnce("(root.page = root.page + 'b', root.page)"), "\"ab\"")
            wait(100)
            compare(root.page, "ab")
        }

        function test_a_later_change_to_what_it_read_doesnt_run_it_again() {
            // (TASK-0916: selecting a chat changed what the expression read while the chat loaded,
            // and the binding ran it again, selecting the chat twice. destroy() waits for the event
            // loop, so the object is still there when the change comes.)
            root.hits = 0
            root.page = "a"
            compare(root.evalOnce("(root.hits = root.hits + 1, root.page)"), "\"a\"")
            root.page = "b"
            root.page = "c"
            wait(100)
            compare(root.hits, 1)
        }

        function test_its_value_comes_back_as_json() {
            compare(root.evalOnce("({ a: 1, b: [true, 'x'] })"), "{\"a\":1,\"b\":[true,\"x\"]}")
            compare(root.evalOnce("root.hits >= 0"), "true")
            compare(root.evalOnce("void 0"), "undefined")
        }

        function test_a_bare_comma_expression_is_one_value() {
            // (Not JSON.stringify's replacer: the expression sits in its own parentheses.)
            root.seen = 0
            compare(root.evalOnce("root.seen = 2, 'x'"), "\"x\"")
            compare(root.seen, 2)
        }

        function test_a_throw_reaches_the_caller() {
            let thrown = false
            try { root.evalOnce("(function () { throw new Error('no') })()") } catch (e) { thrown = true }
            verify(thrown)
        }
    }
}
