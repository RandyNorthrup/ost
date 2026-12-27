// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Files picked in the system's dialog go to the chat, post, form or folder
// it was opened for, whatever shows when it answers: the dialog can't be
// relied on to close when another chat opens. The Shared tab and Teams
// free's Files tab send them at once; a message box holds them for Send.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me"; userName: "Me"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: chatStore; property var list: []; property var byId: ({}); function isGroup(id) { return true } }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string a: "19:ost-picked-a@thread.v2"
    readonly property string b: "19:ost-picked-b@thread.v2"
    // (One that exists: Qt's dialog takes no other.)
    readonly property string file: Qt.resolvedUrl("tst_picked_files_keep_their_chat.qml").toString()
    readonly property string folder: Qt.resolvedUrl(".").toString().replace(/\/$/, "")
    readonly property string path: decodeURIComponent(file.replace("file://", ""))

    TestCase {
        name: "PickedFilesKeepTheirChat"
        when: windowShown

        function init() {
            backend.userMri = "8:orgid:me"; backend.personalAccount = false
            for (const x of [backend, chatBackend, filesBackend]) x.mockCalls = []
        }
        function made(name, props) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/" + name + ".qml"))
            compare(c.status, Component.Ready, c.errorString())
            const o = createTemporaryObject(c, top, Object.assign({ width: 1000, height: 760 }, props))
            verify(o)
            return o
        }
        function chat(id) { return made("Conversation", { chatId: id, chatName: "A", isGroup: true, messages: [] }) }
        /// The system file dialog under `o` titled `title`.
        function dialog(o, title, seen) {
            seen = seen || new Set()
            if (!o || typeof o !== "object" || seen.has(o)) return null
            seen.add(o)
            if (/FileDialog|FolderDialog/.test(String(o)) && o.title === title) return o
            for (const l of [o.resources, o.children, o.data]) for (let i = 0; l && i < l.length; i++) { const d = dialog(l[i], title, seen); if (d) return d }
            return dialog(o.item, title, seen)
        }
        // (The file is chosen before: an open dialog takes only one of the
        // folder it shows.)
        function opens(d) { if (d.selectedFile !== undefined) d.selectedFile = top.file; d.start ? d.start() : d.open(); verify(d.visible) }
        function answer(d) { d.accept(); verify(!d.visible) }
        function sent() { return chatBackend.mockCalls.filter(c => /^send/.test(c[0]) && c[0] !== "sendRefusal") }
        function cases() {
            return [{ tag: "the same chat", to: top.a }, { tag: "another chat", to: top.b }, { tag: "back again", to: top.b, back: true },
                    { tag: "someone else signed in", to: top.b, other: true }]
        }
        function goes(conv, d) {
            conv.chatId = d.to
            if (d.back) conv.chatId = top.a
            if (d.other) backend.userMri = "8:orgid:another"
        }

        function test_a_boxs_files_data() { return cases() }
        function test_a_boxs_files(d) {
            const conv = chat(top.a), pick = dialog(conv, "Upload from this device"), box = conv.composeForTest()
            verify(pick)
            opens(pick)
            goes(conv, d)
            chatBackend.mockCalls = []
            answer(pick)
            const here = d.to === top.a || !!d.back
            compare(chatBackend.mockCalls.filter(c => c[0] === "startAttachUpload"), d.other ? [] : [["startAttachUpload", top.a, top.path]], "uploads for its own chat")
            compare(conv.pendingFiles, here ? [top.path] : [], "in the box shown")
            compare(box.bannerText, d.other ? "Couldn't attach the file. Please try again." : "")
            if (here) return
            conv.chatId = top.a
            compare(conv.pendingFiles, d.other ? [] : [top.path], "in its own chat's")
            conv.chatId = top.b
            compare(conv.pendingFiles, [])
            compare(sent(), [])
        }

        // With what the chat's box held already.
        function test_kept_with_what_its_box_holds() {
            const conv = chat(top.a), pick = dialog(conv, "Upload from this device")
            conv.pendingFiles = ["/tmp/ost-picked-first.pdf"]
            opens(pick)
            conv.chatId = top.b
            conv.pendingFiles = ["/tmp/ost-picked-bs.pdf"]
            answer(pick)
            compare(conv.pendingFiles, ["/tmp/ost-picked-bs.pdf"])
            conv.chatId = top.a
            compare(conv.pendingFiles, ["/tmp/ost-picked-first.pdf", top.path])
        }

        // Teams free's Attach media: into the box it was opened in.
        function test_attached_media_data() { return cases().slice(0, 3) }
        function test_attached_media(d) {
            backend.personalAccount = true
            const conv = chat(top.a), box = conv.composeForTest(), pick = dialog(box, "Attach media")
            verify(pick)
            opens(pick)
            goes(conv, d)
            answer(pick)
            const here = d.to === top.a || !!d.back
            compare(conv.pendingFiles, here ? [top.path] : [])
            compare(box.bannerText, here ? "" : "Couldn't attach the file. Please try again.")
        }

        // The chat's Shared tab sends at once: to the chat the dialog was
        // opened in.
        function test_the_shared_tab_data() { return cases() }
        function test_the_shared_tab(d) {
            const conv = chat(top.a)
            conv.tab = "Shared"
            tryVerify(() => !!conv.sharedTabForTest())
            const pick = dialog(conv.sharedTabForTest(), "Upload from this device")
            verify(pick)
            opens(pick)
            goes(conv, d)
            answer(pick)
            compare(sent(), d.other ? [] : [["sendChatWindowFiles", top.a, top.file, ""]])
            compare(backend.mockCalls.filter(c => c[0] === "showToast").length, d.other ? 1 : 0, "said when it isn't sent")
        }

        // Teams free's Files tab, which stays while an upload is on its way
        // (else it goes with its chat, and its dialog with it).
        function test_teams_frees_files_tab_data() { return cases() }
        function test_teams_frees_files_tab(d) {
            backend.personalAccount = true
            const conv = chat(top.a)
            conv.tab = "Files"
            tryVerify(() => !!conv.personalFilesForTest())
            const view = conv.personalFilesForTest(), pick = dialog(view, "Upload")
            verify(pick)
            const uploads = () => filesBackend.mockCalls.filter(c => c[0] === "driveAction" && String(c[1]).endsWith("personal_tab_upload"))
            view.uploadForTest(["/tmp/ost-picked-first.pdf"])
            compare(uploads().length, 1)
            opens(pick)
            goes(conv, d)
            answer(pick)
            filesBackend.driveActionDone(uploads()[0][1], "", "")
            compare(uploads().slice(1).map(c => JSON.parse(c[3])).map(u => [u.chat, u.path]), d.other ? [] : [[top.a, top.path]])
        }

        // A channel's Shared tab: the folder the dialog was opened in.
        function test_a_channels_folder_data() {
            return [{ tag: "upload files", title: "Upload files" }, { tag: "someone else signed in", title: "Upload files", other: true }, { tag: "upload a folder", title: "Upload folder" }]
        }
        function test_a_channels_folder(d) {
            const view = made("ChannelFiles", { teamId: "team", channelId: "19:one@thread.tacv2", channelName: "One", ui: theme, mainApi: backend, filesApi: filesBackend })
            view.trail = [{ name: "One", drive_id: "drive1", id: "folder1" }]
            const pick = dialog(view, d.title)
            verify(pick)
            opens(pick)
            view.channelId = "19:two@thread.tacv2"; view.channelName = "Two"
            view.trail = [{ name: "Two", drive_id: "drive2", id: "folder2" }]
            if (d.other) backend.userMri = "8:orgid:another"
            if (d.title === "Upload folder") { pick.selectedFolder = top.folder; pick.accept() }
            else answer(pick)
            const up = filesBackend.mockCalls.filter(c => c[0] === "uploadTo").map(c => c.slice(2))
            compare(up, d.other ? [] : [["drive1", "folder1", d.title === "Upload folder" ? decodeURIComponent(top.folder.replace("file://", "")) : top.path]])
        }

        // A post's thread, in the view that shows another by then.
        function test_a_threads_reply_data() { return [{ tag: "the same post", to: "1700000000001" }, { tag: "another post", to: "1700000000002" }] }
        function test_a_threads_reply(d) {
            const view = made("PostThread", { channelId: "19:one@thread.tacv2", rootId: "1700000000001" }), pick = dialog(view, "Upload from this device")
            verify(pick)
            opens(pick)
            view.rootId = d.to
            answer(pick)
            compare(view.pendingFiles, d.to === "1700000000001" ? [top.path] : [])
        }

        // Attach media in the boxes that outlast what they're for: a
        // thread's when another post shows, the new chat's in the next form.
        function test_media_in_a_box_of_its_own_data() {
            const rows = []
            for (const view of ["PostThread", "NewChat"]) for (const personal of [false, true]) for (const again of [false, true])
                rows.push({ tag: view + (personal ? ", Teams free" : ", work") + (again ? ", another" : ", the same"), view: view, personal: personal, again: again })
            return rows
        }
        function test_media_in_a_box_of_its_own(d) {
            backend.personalAccount = d.personal
            chatBackend.mockReturns = ({ composePictureCopy: JSON.stringify({ path: top.path }) })
            const view = made(d.view, d.view === "PostThread" ? { channelId: "19:one@thread.tacv2", rootId: "1700000000001" } : {})
            const box = view.composeForTest(), pick = dialog(box, "Attach media")
            let picked = 0
            box.mediaPicked.connect(() => picked++)
            verify(pick)
            opens(pick)
            if (d.again) { if (d.view === "PostThread") view.rootId = "1700000000002"; else view.reset() }
            answer(pick)
            compare(d.personal ? picked : box.media.length, d.again ? 0 : 1)
            compare(box.bannerText, d.again ? "Couldn't attach the file. Please try again." : "")
        }

        // A file for a message being edited: its box goes with the edit, and
        // the dialog with it.
        function test_an_edits_files() {
            const conv = chat(top.a), of = id => ({ id: id, kind: "message", sender: "Me", sender_mri: "8:orgid:me", mine: true, time: 1700000000, day: "Today", text: "hello", html: "<p>hello</p>", reactions: [] })
            conv.messages = [of("1700000000001"), of("1700000000002")]
            conv.messageHostForTest().editingId = "1700000000001"
            const editing = () => { let b = null; const look = o => { if (!o || b) return; if (o.editing === true && o.editLocalFiles !== undefined) { b = o; return } for (let i = 0; o.children && i < o.children.length; i++) look(o.children[i]) }; look(conv); return b }
            tryVerify(() => !!editing())
            const pick = dialog(editing(), "Upload from this device")
            verify(pick)
            let gone = false
            pick.Component.destruction.connect(() => gone = true)
            pick.selectedFile = top.file
            pick.open()
            conv.messageHostForTest().editingId = "1700000000002"
            tryVerify(() => gone)
            tryVerify(() => !!editing())
            compare(editing().editLocalFiles, [])
        }

        // The new chat's form: the next one isn't given the last one's.
        function test_a_new_chats_form_data() { return [{ tag: "the same form", again: false }, { tag: "another form", again: true }] }
        function test_a_new_chats_form(d) {
            const form = made("NewChat", { backendRef: chatBackend }), pick = dialog(form, "Upload from this device")
            verify(pick)
            opens(pick)
            if (d.again) form.reset()
            answer(pick)
            compare(form.pendingFiles, d.again ? [] : [top.path])
        }
    }
}
