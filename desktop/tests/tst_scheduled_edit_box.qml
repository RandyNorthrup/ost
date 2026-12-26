// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A scheduled message's edit box (TASK-1165): no Attach files, no files or
// clip in what Done sends (its edit can't send them: 0.6.0 to 0.6.7 offered
// Attach and the file silently didn't go), and the message's own files
// without a remove button (the edit carries them over unchanged). Words and
// pictures in the text are as in any edit. scheduled_edit_boxes.test.mjs
// checks that each of the three places sets it. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800; height: 600

    Ost.Theme { id: theme }
    // The box reads its backends through the Backends registry.
    Component.onCompleted: { Backends.chat = chatBackend; Backends.appHost = appHostBackend; Backends.core = coreBackend }
    QtObject {
        id: chatBackend
        function editDraftJson(id) { return "" }
        function dropEditDraft(id) {}
        function editorClose() {}
        function editorSetText() {}
        function channelAction() {}
        property string currentChatId: "19:chat@thread.v2"
    }
    QtObject {
        id: appHostBackend
        function loopHostRequest() {}
    }
    QtObject {
        id: coreBackend
        property bool networkOffline: false
    }
    Ost.ComposeBox { id: scheduled; width: 600; editing: true; scheduledEdit: true }
    Ost.ComposeBox { id: plain; width: 600; editing: true }

    readonly property var file: ({ object_url: "https://contoso-my.sharepoint.com/personal/a/Documents/plan.txt", name: "plan.txt", title: "plan.txt" })
    function message(id) { return { id: id, html: "<p>at two</p>", text: "at two", files: [root.file], scheduled_at: Date.now() + 3600 * 1000 } }
    // The visible remove buttons of the box's file cards.
    function removes(item) {
        let n = 0
        for (const c of item.children) {
            if (c.visible && c.Accessible.name === "Remove attachment") n++
            n += removes(c)
        }
        return n
    }

    TestCase {
        name: "ScheduledEditBox"
        when: windowShown
        function init() {
            for (const b of [scheduled, plain]) { b.clear(); b.editLocalFiles = []; b.videoClip = null }
        }

        function test_a_scheduled_edit_offers_no_attach() {
            scheduled.setMessage(root.message("scheduled:1797000000101"))
            plain.setMessage(root.message("1797000000102"))
            wait(50)
            // (attachButton() is the box itself when no Attach shows.)
            verify(plain.attachButton() !== plain, "an ordinary edit offers Attach files")
            compare(scheduled.attachButton(), scheduled, "a scheduled one doesn't")
        }

        function test_done_sends_no_files_or_clip() {
            scheduled.setMessage(root.message("scheduled:1797000000103"))
            scheduled.editLocalFiles = ["/tmp/ost-1165.txt"]
            scheduled.videoClip = { id: "0-wus-d1-clip", url: "https://us-api.asm.skype.com/v1/objects/0-wus-d1-clip", duration: 4000, width: 1280, height: 720 }
            const x = JSON.parse(scheduled.editExtras())
            compare(x.files, "")
            verify(x.clip === undefined, JSON.stringify(x))
            plain.setMessage(root.message("1797000000104"))
            plain.editLocalFiles = ["/tmp/ost-1165.txt"]
            compare(JSON.parse(plain.editExtras()).files, "/tmp/ost-1165.txt", "an ordinary edit still sends its files")
        }

        function test_the_messages_files_show_without_remove() {
            scheduled.setMessage(root.message("scheduled:1797000000105"))
            plain.setMessage(root.message("1797000000106"))
            wait(50)
            compare(scheduled.editFiles.length, 1, "its file shows")
            compare(root.removes(scheduled), 0, "with no remove button")
            verify(root.removes(plain) > 0, "an ordinary edit's file can be removed")
        }

        function test_its_words_still_edit() {
            scheduled.setMessage(root.message("scheduled:1797000000107"))
            compare(scheduled.plainText(), "at two")
        }
    }
}
