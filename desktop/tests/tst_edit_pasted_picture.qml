// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A picture pasted into an edit box as HTML never goes unsaid (TASK-1071).
// The paste goes through src/netguard.cpp's insertSanitized: the
// clipboard's HTML through OST's sanitizer (src/html_safe.rs, RICH keeps a
// data:image picture), then TextEdit.insert at the cursor; the box's own
// pastePicture is skipped while editing. The box then shows a picture no
// item names, which an edit would send without (teams_html_with_media
// leaves it out). Done (trySubmit) asks send_refusal first, as an edit of
// its message ("edit:<id>"), with the box's export and mediaInUse():
// compose_loss refuses it, and the edit stays open with everything in it.
Item {
    id: root
    width: 800; height: 600
    Component.onCompleted: { Backends.chat = chatBackend; Backends.appHost = appHostBackend }

    Ost.Theme { id: theme }
    QtObject {
        id: chatBackend
        function editDraftJson(id) { return "" }
        function dropEditDraft(id) {}
        function editorClose() {}
        function editorSetText() {}
        function channelAction() {}
        property string currentChatId: "19:a_b@unq.gbl.spaces"
        // What Done's check asked (send_refusal), and its answer.
        property var asked: []
        property string answer: ""
        function sendRefusal(kind, body, media, quote, at, clip) { asked = asked.concat([{ kind: kind, body: body, media: JSON.parse(media) }]); return answer }
    }
    QtObject { id: appHostBackend; function loopHostRequest() {} }
    Ost.ComposeBox { id: box; width: 600; editing: true }

    // The <img>s of `html` that no entry of `media` names (what
    // lost_pictures counts, OST's own icons aside).
    function unnamed(html, media) {
        const srcs = (html.match(/<img\b[^>]*>/gi) || []).map(t => (t.match(/src="([^"]*)"/i) || [])[1] || "")
        return srcs.filter(s => !media.some(m => m.src === s || theme.esc(m.src) === s))
    }

    function richOf(item) {
        for (const c of item.children) {
            if (c.mockCalls !== undefined && typeof c.exportHtml === "function") return c
            const r = richOf(c)
            if (r) return r
        }
        return null
    }
    TestCase {
        name: "EditPastedPicture"
        when: windowShown
        function test_a_picture_pasted_into_an_edit_goes_or_the_edit_says_so() {
            const pic = { src: "file:///tmp/ost-test-none/shot.png", kind: "image", id: "0-wus-d8-6d53", title: "", url: "https://us-api.asm.skype.com/v1/objects/0-wus-d8-6d53/views/imgo", width: 101, height: 51 }
            box.setMessage({ id: "1797900000030", html: "<p>see</p>", text: "see",
                             edit_html: "<p>see <img src=\"" + pic.src + "\" width=\"101\" height=\"51\"></p>", edit_media: [pic] })
            // Ctrl+V of HTML with a picture in it, as insertSanitized puts
            // the sanitizer's output in (cursor at the end).
            box.focusEditor()
            const at = box.plainText().length
            box.insertHtmlAt(at, "<p>and this <img src=\"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAGUAAAAzCAIAAAAByVFyAAAAm0lEQVR4nO3OUQkAIABEsetfWiv4Nx4IC7Cd7XvnBy1+0OIHLX7Q4gctftDiBy1+0OIHLX7Q4gctftDiBy1+0OIHLX7Q4gctftDiBy1+0OIHLX7Q4gctftDiBy1+0OIHLX7Q4gctftDiBy1+0OIHLX7Q4gctftDiBy1+0OIHLX7Q4gctftDiBy1+0OIHLX7Q4gctftDiBy1+0HIBR6gMDldi8NcAAAAASUVORK5CYII=\"></p>")
            const html = box.editorHtml()
            const shown = (html.match(/<img\b/gi) || []).length
            compare(shown, 2, "the box shows both pictures")
            const lost = unnamed(html, box.mediaInUse())
            console.log("EDIT-PASTE shown=" + shown + " inUse=" + box.mediaInUse().length + " picturesLost=" + box.picturesLost() + " unnamed=" + lost.length)
            // The rule: every picture the box shows goes, or the box keeps
            // the edit and says why.
            // Done (Enter or the Done button) is trySubmit: preSendCheck asks
            // send_refusal with the box's export and mediaInUse before submit.
            const rich = richOf(box)
            rich.mockReturns = { exportHtml: () => box.editorHtml() }
            let submitted = 0
            const count = () => submitted++
            box.submit.connect(count)
            chatBackend.answer = "A picture in this message can't be sent. Remove it and add it again."
            box.trySubmit()
            box.submit.disconnect(count)
            compare(chatBackend.asked.length, 1, "Done asked the backend's check")
            // (As an edit of its message: that message's own kept pictures
            // go with it, and no other message's.)
            compare(chatBackend.asked[0].kind, "edit:1797900000030")
            const a = chatBackend.asked[0]
            console.log("EDIT-DONE asked kind=" + a.kind + " imgs=" + (a.body.match(/<img\b/gi) || []).length + " media=" + a.media.length + " unnamed=" + unnamed(a.body, a.media).length + " submitted=" + submitted)
            compare(unnamed(a.body, a.media).length, 1, "the check got the unnamed picture, which lost_pictures counts")
            compare(submitted, 0, "refused: Done doesn't close the edit")
            compare((box.editorHtml().match(/<img\b/gi) || []).length, 2, "both pictures still in the box")
        }
        // A picture kept as it came (TASK-1071) is named for a screen
        // reader while its stand-in is in the box.
        function test_a_kept_pictures_stand_in_is_named() {
            const kept = { src: "ost-kept:0", kind: "kept", id: "1797900000031", title: "chart", url: "<img src=\"../hostedContents/1/$value\" alt=\"chart\">" }
            box.setMessage({ id: "1797900000031", html: "<p>see chart</p>", text: "see chart",
                             edit_html: "<p>see <img src=\"ost-kept:0\" width=\"240\" height=\"180\" alt=\"chart\"> end</p>", edit_media: [kept] })
            compare(box.keptPicturesText, "Picture chart")
            box.setHtml("<p>see end</p>")
            compare(box.keptPicturesText, "")
        }
    }
}
