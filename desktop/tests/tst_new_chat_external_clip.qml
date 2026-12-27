// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// New chat with a recorded clip in its box when someone external or on
// Teams free is picked (NewChat.qml clipKept): Teams turns clips off in a
// chat with them, so the clip can't go. The box says so (Teams' own "is
// outside your org" sentence) as they're picked and again at Send, before
// anything goes, and the clip stays in the box to remove; nothing is sent.
// Once it's removed, the text goes. With no one external, the clip goes
// with the message. (Mri, a singleton this folder import doesn't load as
// one, warns where NewChat asks it; the people here are picked as
// external or not by their own flag.) Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    // What NewChat.qml reads from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend }

    readonly property var clip: ({ path: "/rec/new-chat.mp4", thumb: "/rec/new-chat.jpg", duration: 4, width: 640, height: 360, uploading: false, id: "", url: "" })
    readonly property var colleague: ({ id: "11111111-2222-3333-4444-555555555555", name: "OST Test 2", mail: "ost.test2@example.org" })
    readonly property var outsider: ({ id: "8:orgid:66666666-7777-8888-9999-000000000000", name: "Ext Person", mail: "ext@example.com", external: true })

    SignalSpy { id: chosenSpy; signalName: "chosen" }

    TestCase {
        name: "NewChatExternalClip"
        when: windowShown

        function form(people) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/NewChat.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const f = createTemporaryObject(c, top, { width: 900, height: 700 })
            verify(f)
            chosenSpy.target = f; chosenSpy.clear()
            f.composeForTest().videoClip = top.clip
            f.picked = people
            return f
        }

        function test_a_clip_with_someone_external_is_kept_and_said() {
            const f = form([top.outsider])
            const box = f.composeForTest()
            // Said as they're picked.
            compare(box.bannerText, "Ext Person is outside your org. Some Teams features aren't available in this chat.")
            box.bannerText = ""
            f.submit()
            compare(chosenSpy.count, 0, "nothing goes")
            compare(box.bannerText, "Ext Person is outside your org. Some Teams features aren't available in this chat.", "said again at Send")
            compare(box.videoClip.path, top.clip.path, "the clip stays in the box")
            // Removed, the message goes without it.
            box.videoClip = null
            box.setPlain("Hello")
            f.submit()
            compare(chosenSpy.count, 1)
            compare(JSON.parse(chosenSpy.signalArguments[0][2]).text, "Hello")
            compare(JSON.parse(chosenSpy.signalArguments[0][2]).clip, null)
        }

        // Taken out of the box, its files go: its recording and its picture.
        function test_a_clip_taken_out_goes_with_its_picture() {
            const f = form([top.colleague])
            const before = backend.mockCalls.length
            f.composeForTest().clipRemoved()
            compare(f.composeForTest().videoClip, null)
            const gone = backend.mockCalls.slice(before).filter(c => c[0] === "removeRecorderFile").map(c => c[1])
            compare(gone, [top.clip.path, top.clip.thumb])
        }

        // The form shows no link previews; the first link's is made as the
        // message goes, as for a box that sends at once (a file on SharePoint
        // goes as its card, with none).
        function test_a_links_preview_is_asked_for_with_the_message() {
            const f = form([top.colleague])
            const box = f.composeForTest()
            box.videoClip = null
            box.setPlain("see this")
            const link = url => "<p>see <a href=\"" + url + "\">this</a></p>"
            for (const [html, want] of [[link("https://example.com/page"), "fetch"], ["<p>see this</p>", ""], [link("https://contoso.sharepoint.com/:w:/s/a/b.docx"), ""]]) {
                // (RichText's export of the box, a stand-in here.)
                box.richForTest().mockReturns = { exportHtml: html }
                const m = JSON.parse(f.message())
                compare(m.html, html)
                compare(m.preview, want, html)
            }
        }

        function test_a_clip_with_no_one_external_goes() {
            const f = form([top.colleague])
            const box = f.composeForTest()
            compare(box.bannerText, "")
            f.submit()
            compare(chosenSpy.count, 1)
            compare(JSON.parse(chosenSpy.signalArguments[0][2]).clip.path, top.clip.path)
        }
    }
}
