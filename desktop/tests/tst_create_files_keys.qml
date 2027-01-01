// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Naming a new file and adding a shortcut in the Files lists, by keyboard
// alone (TASK-1419). Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    FilesBackend { id: filesBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.CreateFiles { id: files; ui: theme; filesApi: filesBackend; mainApi: backend; folder: ({ drive_id: "d", id: "f" }) }

    KeyTestCase {
        id: t
        name: "CreateFilesKeys"

        function type(text) { for (const c of text) keyClick(c) }
        function field(name) { onStop(name); verify(focused() instanceof TextInput, name + " is a field") }
        /// What was asked of the drive last: what, and with what.
        function asked() {
            const c = filesBackend.mockCalls.filter(c => c[0] === "driveAction").pop()
            return c ? { op: c[1].split(":").pop(), args: JSON.parse(c[3]), answer: (result, error) => filesBackend.driveActionDone(c[1], result ? JSON.stringify(result) : "", error || "") } : null
        }

        function init() {
            guard()
            opener.forceActiveFocus()
            filesBackend.mockCalls = []
        }
        function cleanup() {
            guarded()
            files.closeForTest()
            tryVerify(() => { const s = files.stateForTest(); return !s.name && !s.link })
        }

        function test_a_new_file_is_named() {
            const name = "Enter your new name"
            files.act("word")
            field(name)
            // (Create is no stop until there is a name.)
            tabs(["Close"])
            keyClick(Qt.Key_Tab); field(name)
            type("plan")
            tabs(["Create"])
            keyClick(Qt.Key_Space)
            compare(asked().op, "create_doc")
            compare(asked().args, { kind: "word", name: "plan" })
            // Refused: on to the name, to be typed over.
            asked().answer(null, "The name is taken")
            field(name)
            compare(focused().selectedText, "plan")
            compare(focused().Accessible.description, "The name is taken")
            keyClick(Qt.Key_Return)
            compare(files.stateForTest().busy, false, "the same name isn't sent again")
            type("b")
            compare(focused().text, "b")
            tabs(["Create"])
            keyClick(Qt.Key_Backtab); field(name)
            keyClick(Qt.Key_Return)
            compare(asked().args, { kind: "word", name: "b" })
            asked().answer({ name: "b.docx" })
            onStop("opener", "made: back where it was opened from")
        }
        function test_the_dialogs_close_by_key_data() {
            return [{ tag: "a file", key: "text", stops: ["Close"] }, { tag: "a link", key: "link", stops: ["_Name", "Cancel", "Close"] }]
        }
        function test_the_dialogs_close_by_key(d) {
            files.act(d.key)
            tryVerify(() => focused() instanceof TextInput)
            for (const s of d.stops) { keyClick(Qt.Key_Tab); if (s.startsWith("_")) field(s.slice(1)); else on(s) }
            keyClick(Qt.Key_Return)
            onStop("opener")
            compare(asked(), null, "nothing was made")
        }
        function test_a_shortcut() {
            files.act("link")
            field("Enter URL")
            type("https://example.com/a")
            keyClick(Qt.Key_Tab); field("Name")
            compare(focused().text, "example.com")
            type("s")
            tabs(["Add shortcut", "Cancel", "Close"])
            keyClick(Qt.Key_Tab); field("Enter URL")
            keyClick(Qt.Key_Enter)
            compare(asked().op, "create_link")
            compare(asked().args, { url: "https://example.com/a", name: "example.coms" })
            asked().answer({ name: "example.coms.url" })
            onStop("opener")
        }
    }
}
