// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A group chat's picture by keyboard (GroupPictureDialog.qml, TASK-0857): the
// pictures are one stop where the arrows pick, the emoticons' categories and
// the emoticons one each where they only move; nothing is sent before Save.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    // (A plain stand-in: the generated one records each call in a property,
    // which loops in a binding.)
    QtObject {
        id: backend
        property int emoticonsVersion: 0
        property string recentReactionsJson: ""
        property int skinTone: 0
        property string catalog: ""
        function emoticonCatalogJson() { return catalog }
        function emoticonCategoryIcon(id) { return "" }
        function emoticonName(key) { return key }
        function emoticonToned(key) { return key }
        function emoticonUrl(key, size) { return "" }
        function emoticonSize(named, hidpi) { return 20 }
        function appPicture(url) { return "" }
        function picture(url) { return "" }
        property string userMri: ""
        signal photoReady(string id)
        signal personNameReady(string id, string name)
        function photoFor(id, name) { return "" }
        function photoKept(id, name) { return "" }
        function photoAbsent(id, name) { return true }
        function knownPersonName(id) { return "" }
        function fileSize(path) { return 1 }
    }
    ChatBackend { id: chatBackend; mockReturns: ({ hasGroupPicture: false }) }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.GroupPictureDialog { id: dlg; th: theme; app: backend; chats: chatBackend }

    KeyTestCase {
        id: t
        name: "GroupPictureDialogKeys"

        readonly property string current: "Selected current custom profile image"
        readonly property string uploadName: "Upload a picture from your computer. To get the best result, choose an image that's at least 1600 by 1600 px. Max size 4 MB."
        readonly property string emojiName: "Select emoji for group profile picture"
        readonly property string saveName: "Save the group chat avatar picture"
        function saves() { return chatBackend.mockCalls.filter(c => c[0] === "setGroupPicture") }
        function start() {
            opener.forceActiveFocus()
            dlg.start("19:group", "Group")
            tryVerify(() => dlg.opened)
            chatBackend.mockCalls = []
        }
        function category(id, title, n) {
            return { id: id, title: title, emoticons: Array.from({ length: n }, (_, i) => ({ id: id + i, description: title + " " + i, diverse: false })) }
        }
        function emojiPage() {
            start()
            tabs(["Close", current, uploadName, emojiName])
            keyClick(Qt.Key_Return)
            compare(dlg.emojiPage, true)
        }

        function init() {
            guard()
            backend.catalog = JSON.stringify([category("s", "Smileys", 60), category("a", "Animals", 10)])
        }
        function cleanup() {
            guarded()
            dlg.close()
            tryVerify(() => !dlg.visible)
        }

        function test_the_pictures() {
            start()
            tabs(["Close", current])
            compare(dlg.picked, "")
            keyClick(Qt.Key_Right); on("Beetle")
            compare(dlg.picked, "Beetle", "the arrows pick")
            keyClick(Qt.Key_Down); on("Nurture growth", "a row down")
            tabs([uploadName, emojiName, saveName, "Close"])
            keyClick(Qt.Key_Tab); on("Nurture growth", "back in on the picked one")
            mouseClick(named(dlg.contentItem, "Unicorn")[0])
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Backtab); on("Unicorn", "picked by the mouse")
            keyClick(Qt.Key_End); on("Celebration")
            const it = focused()
            const y = it.mapToItem(dlg.contentItem, 0, 0).y
            verify(y >= 190 && y + it.height <= 525, "scrolled into sight: " + y)
            compare(saves().length, 0, "nothing is sent before Save")
        }

        function test_save_once_and_kept_while_saving() {
            start()
            tabs(["Close", current])
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            on(emojiName, "nothing picked: Save, last, is no stop")
            keyClick(Qt.Key_Backtab); on(uploadName)
            keyClick(Qt.Key_Backtab); on(current)
            keyClick(Qt.Key_Right)
            tabs([uploadName, emojiName, saveName])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(saves().length, 1, "once, however often")
            compare(saves()[0][2], "preset:Beetle")
            on(saveName, "it keeps the focus while saving")
            chatBackend.groupPictureSaved("19:group", "500")
            keyClick(Qt.Key_Space)
            compare(saves().length, 2)
            chatBackend.groupPictureSaved("19:group", "")
            tryVerify(() => !dlg.visible)
            onStop("opener")
        }

        function test_the_emoji_page() {
            emojiPage()
            on("Smileys", "it opens on the categories")
            keyClick(Qt.Key_Right); on("Animals")
            compare(dlg.emojiTab, 0, "the arrows only move")
            keyClick(Qt.Key_Return)
            compare(dlg.emojiTab, 1)
            on("Animals", "the tab keeps the keyboard")
            tabs(["Animals 0"])
            keyClick(Qt.Key_Down); on("Animals 8")
            compare(dlg.picked, "")
            keyClick(Qt.Key_Space)
            compare(dlg.picked, "emoji:a8")
            tabs(["Back", saveName, "Close", "Animals", "Animals 8"])
            // Another category starts at its first.
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Space)
            compare(dlg.emojiTab, 0)
            tabs(["Smileys 0"])
            keyClick(Qt.Key_End); on("Smileys 59")
            const it = focused()
            const y = it.mapToItem(dlg.contentItem, 0, 0).y
            verify(y >= 249 && y + it.height <= 525, "scrolled into sight: " + y)
            tabs(["Back"])
            keyClick(Qt.Key_Return)
            compare(dlg.emojiPage, false)
            on(emojiName)
        }
        // Every picture that lands bumps the version: the emoticons aren't
        // made anew by it.
        function test_a_picture_landing_leaves_the_keyboard() {
            emojiPage()
            tabs(["Smileys 0"])
            keyClick(Qt.Key_Right); on("Smileys 1")
            const it = focused()
            backend.emoticonsVersion++
            compare(focused(), it, "the same button")
            on("Smileys 1")
        }
        function test_no_emoticons_yet() {
            backend.catalog = ""
            emojiPage()
            on("Back")
            tabs(["Close", "Back"])
        }
        function test_the_emoji_page_by_mouse() {
            start()
            mouseClick(named(dlg.contentItem, emojiName)[0])
            compare(dlg.emojiPage, true)
            compare(outline(named(dlg.contentItem, "Smileys")[0]).visible, false)
            tabs(["Close", "Smileys"])
            mouseClick(named(dlg.contentItem, "Back")[0])
            compare(outline(named(dlg.contentItem, emojiName)[0]).visible, false)
        }

        // An uploaded picture comes first, and says so in a bar.
        function test_an_uploaded_picture() {
            start()
            dlg.uploaded = "/nowhere/picture.png"
            dlg.picked = "file:/nowhere/picture.png"
            dlg.uploadNote = true
            tabs(["Close", "Uploaded picture", "Dismiss"])
            keyClick(Qt.Key_Return)
            compare(dlg.uploadNote, false)
            on(uploadName, "the bar is gone: on to Upload")
            keyClick(Qt.Key_Backtab); on("Uploaded picture")
            keyClick(Qt.Key_Right); on(current)
            // Another one takes its place: the keyboard stays on its picture.
            dlg.uploaded = ""
            on(current)
        }

        function test_upload_opens_the_file_dialog() {
            start()
            tabs(["Close", current, uploadName])
            keyClick(Qt.Key_Return)
            const files = Array.from(dlg.contentData).find(o => o.nameFilters !== undefined)
            verify(files.visible, "the file dialog is open")
            files.close()
            top.Window.window.requestActivate()
            on(uploadName)
        }

        function test_close_and_esc() {
            start()
            tabs(["Close"])
            keyClick(Qt.Key_Space)
            tryVerify(() => !dlg.visible)
            onStop("opener")
            start()
            verify(!outline(focused()), "opened again it starts over")
            tabs(["Close", current])
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dlg.visible)
            compare(saves().length, 0)
            start()
            tabs(["Close", current])
        }
    }
}
