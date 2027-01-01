// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A document opened in its app is a copy on this device, and OST says so as
// it opens (TASK-0998): Open in app on a OneDrive or channel file, and an
// event's attachment. A file that didn't open, one its app only shows (a
// PDF) and a download say nothing of the kind. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    readonly property string says: "You're editing a copy. Changes you save don't go to Teams."

    Ost.Theme { id: theme }

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}", openLocalPath: true }) }
    FilesBackend { id: filesBackend }
    ChatBackend { id: chatBackend; mockReturns: ({ composeCopilotJson: "{}" }) }

    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend; Backends.chat = chatBackend }

    Component { id: actionsComponent; Ost.FileActions { anchors.fill: parent } }
    Component { id: formComponent; Ost.MeetingForm { anchors.fill: parent } }

    TestCase {
        name: "OpenInAppNotice"
        when: windowShown

        function init() { backend.mockCalls = []; filesBackend.mockCalls = [] }

        function called(of, name) { return of.mockCalls.filter(c => c[0] === name).map(c => c.slice(1)) }

        function test_open_in_app_data() {
            return [
                { tag: "opened", result: { path: "/copies/Plan.docx" }, error: "", toast: root.says, opened: [["/copies/Plan.docx"]] },
                { tag: "failed", result: {}, error: "Access denied", toast: "The file couldn't be opened: Access denied", opened: [] }
            ]
        }
        function test_open_in_app(row) {
            const actions = createTemporaryObject(actionsComponent, root)
            actions.actForTest({ id: "01PLAN", drive_id: "b!drive", name: "Plan.docx", kind: "docx", is_folder: false,
                                 web_url: "https://contoso-my.sharepoint.com/personal/a/Documents/Plan.docx" }, "Open in app")
            const asked = called(filesBackend, "driveAction")
            compare(asked.length, 1)
            verify(asked[0][0].endsWith(":open_app"), asked[0][0])
            filesBackend.driveActionDone(asked[0][0], JSON.stringify(row.result), row.error)
            compare(actions.stateForTest().toast, row.toast)
            compare(called(backend, "openLocalPath"), row.opened)
        }

        function test_an_events_attachment_data() {
            return [
                { tag: "document", r: { path: "/copies/Agenda.docx", download: false, editable: true }, toasts: [[root.says, "success"]], opened: [["/copies/Agenda.docx"]] },
                { tag: "shown only", r: { path: "/copies/Agenda.pdf", download: false, editable: false }, toasts: [], opened: [["/copies/Agenda.pdf"]] },
                { tag: "downloaded", r: { path: "/home/Agenda.docx", download: true, editable: true }, toasts: [], opened: [] },
                { tag: "failed", r: {}, error: "No", toasts: [], opened: [] }
            ]
        }
        function test_an_events_attachment(row) {
            const form = createTemporaryObject(formComponent, root)
            form.actionDone("attachmentFile", row.r, row.error || "")
            compare(called(backend, "showToast"), row.toasts)
            compare(called(backend, "openLocalPath"), row.opened)
        }
    }
}
