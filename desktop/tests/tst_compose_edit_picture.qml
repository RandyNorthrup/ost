// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// An edit whose box shows a picture that wouldn't go (TASK-1108): Done
// asks the backend's check first, as Send does, and on a refusal the edit
// box stays open with the text and the picture in it and the same words in
// its banner; nothing is handed over. For a sent and a scheduled
// message's edit box. The fake backend (`chatBackend`) refuses with
// `refuse`. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800; height: 600
    Component.onCompleted: { Backends.chat = chatBackend; Backends.appHost = appHostBackend }

    Ost.Theme { id: theme }
    QtObject {
        id: chatBackend
        property string refuse: ""
        property var asked: []
        function sendRefusal(kind, body, media, quote, schedule, clip) { asked = asked.concat([[body, media]]); return refuse }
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
    Ost.ComposeBox { id: sent; width: 600; editing: true; property int submits: 0; onSubmit: submits += 1 }
    Ost.ComposeBox { id: scheduled; width: 600; editing: true; scheduledEdit: true; property int submits: 0; onSubmit: submits += 1 }
    readonly property string lost: "A picture in this message can't be sent. Remove it and add it again."

    TestCase {
        name: "ComposeEditPicture"
        when: windowShown
        function init() {
            chatBackend.refuse = ""; chatBackend.asked = []
            for (const b of [sent, scheduled]) { b.clear(); b.submits = 0; b.bannerText = "" }
        }

        function test_done_keeps_the_box_open_with_its_picture_data() {
            return [{ tag: "sent", box: sent, id: "1797000001108" }, { tag: "scheduled", box: scheduled, id: "scheduled:1797000001108" }]
        }
        function test_done_keeps_the_box_open_with_its_picture(d) {
            const pic = { kind: "gif", src: "file:///tmp/ost-1108.gif", url: 5, title: "Party", width: 64, height: 48 }
            d.box.setMessage({ id: d.id, html: "<p>my edit</p>", text: "my edit" })
            d.box.media = [pic]
            const held = d.box.plainText()
            chatBackend.refuse = root.lost
            d.box.trySubmit()
            compare(d.box.submits, 0, "nothing is handed over")
            compare(d.box.bannerText, root.lost)
            compare(d.box.plainText(), held)
            compare(d.box.media, [pic])
            compare(chatBackend.asked.length, 1, "the check was asked")
            // Allowed: Done hands it over.
            chatBackend.refuse = ""
            d.box.trySubmit()
            compare(d.box.submits, 1)
        }
    }
}
