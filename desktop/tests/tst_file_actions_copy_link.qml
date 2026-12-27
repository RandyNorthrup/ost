// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Copy link on a file, when its link can't be made: Teams' words on the
// notice, never what SharePoint answered (TASK-1248). Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    FilesBackend { id: filesBackend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend; Backends.chat = chatBackend }

    Component { id: actionsComponent; Ost.FileActions { anchors.fill: parent } }

    TestCase {
        name: "FileActionsCopyLink"
        when: windowShown

        readonly property string refusal: "403 Forbidden: 'Plan for Ann.docx' may not be shared from 'Contoso Secret'"
        readonly property var plan: ({ id: "f1", name: "Plan for Ann.docx", is_folder: false, drive_id: "d1", web_url: "https://contoso.sharepoint.com/Plan.docx",
                                       sp_item: "i", sp_list: "l", sp_site: "https://contoso.sharepoint.com" })

        function lastAsk(kind) {
            const calls = filesBackend.mockCalls.filter(c => c[0] === "shareAction" && String(c[1]).endsWith(kind))
            verify(calls.length > 0, "nothing asked for " + kind)
            return calls[calls.length - 1][1]
        }
        function start() {
            filesBackend.mockCalls = []
            backend.mockCalls = []
            const fa = createTemporaryObject(actionsComponent, top)
            verify(fa)
            fa.copyLinkFor(plan)
            return fa
        }
        function saysSo(fa) {
            compare(fa.stateForTest().toast, "Couldn't copy link.: Try again later.")
            compare(fa.stateForTest().link, false)
            compare(backend.mockCalls.filter(c => c[0] === "copyText").length, 0)
        }

        // What the file's sharing allows couldn't be read.
        function test_no_answer_about_the_files_sharing() {
            const fa = start()
            filesBackend.shareDone(lastAsk("info"), "", refusal)
            saysSo(fa)
        }

        // The link itself was refused.
        function test_the_link_is_refused() {
            const fa = start()
            filesBackend.shareDone(lastAsk("info"), JSON.stringify({ default_existing: false, default_scope: 1, default_edit: false, direct_url: plan.web_url }), "")
            compare(fa.stateForTest().toast, "")
            filesBackend.shareDone(lastAsk("link"), "", refusal)
            saysSo(fa)
        }
    }
}
