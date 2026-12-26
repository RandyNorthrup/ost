// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Rename's Suggested names (TASK-1207 #3): Get new suggestions is drawn
// over the accordion's header, whose own tap folds the names away. One
// click on it must ask for new names and leave the names open, not fold
// them. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    QtObject {
        id: files
        property var ops: []
        signal driveActionDone(string op, string result, string error)
        function driveAction(op, args, extra) { ops = ops.concat([op]) }
    }
    QtObject { id: chat; property string composeCopilotJson: "{\"rename\": true}"; signal accountGone() }
    Component.onCompleted: { Backends.core = backend; Backends.files = files; Backends.chat = chat }

    Component { id: actionsComponent; Ost.FileActions { anchors.fill: parent } }

    TestCase {
        name: "NestedTapsProofRename"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], pred)
                if (f) return f
            }
            return null
        }
        function suggestOps() { return files.ops.filter(o => /:rename_suggest$/.test(o)) }
        function answer(op, names) { files.driveActionDone(op, JSON.stringify({ names: names }), "") }

        function test_get_new_suggestions_keeps_the_names_open() {
            const fa = createTemporaryObject(actionsComponent, top)
            verify(fa)
            fa.renameOpenForTest({ id: "f1", name: "Plan.docx", is_folder: false, drive_id: "d1" })
            tryVerify(() => fa.stateForTest().rename, 2000, "Rename open")
            compare(fa.renameSuggestionsForTest().offered, true)
            fa.renameToggleSuggestionsForTest()
            compare(fa.renameSuggestionsForTest().open, true)
            compare(suggestOps().length, 1)
            answer(suggestOps()[0], ["Plan v2", "Q1 plan", "Team plan"])
            tryVerify(() => !fa.renameSuggestionsForTest().loading && fa.renameSuggestionsForTest().names.length === 3, 2000, "three names")
            let again = null
            tryVerify(() => !!(again = find(top.Window.contentItem, i => i.visible && i.Accessible.name === "Get new suggestions")), 2000, "Get new suggestions shown")
            mouseClick(again, again.width / 2, again.height / 2)
            compare(suggestOps().length, 2, "new names asked for once")
            compare(fa.renameSuggestionsForTest().open, true, "the names stay open")
        }
    }
}
