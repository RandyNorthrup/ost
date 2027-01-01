// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The message box's picker by keyboard (FunPicker.qml, TASK-0857): its tabs
// are one stop, each set of emoticons, GIFs, stickers, categories and packs
// another with the arrows through it; what opens a page starts on Back; new
// results never leave the keyboard on another GIF. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    // (Plain stand-ins: the generated ones record each call in a property,
    // which loops in a binding.)
    QtObject {
        id: backend
        property int emoticonsVersion: 0
        property string recentReactionsJson: JSON.stringify(["e1", "e2", "e3"])
        property int skinTone: 0
        function emoticonCatalogJson() { return JSON.stringify([{ id: "s", title: "Smileys", emoticons: [{ id: "s0", description: "Smile", diverse: false }] }]) }
        function emoticonCategoryIcon(id) { return "" }
        function emoticonName(key) { return "Emoji " + key }
        function emoticonToned(key) { return key }
        function emoticonUrl(key, size) { return "" }
        function emoticonSize(named, hidpi) { return 20 }
        function appPicture(url) { return "" }
        // (A picture of OST's own for each: the caption editor waits for one.
        // A PNG, which Qt reads without a plugin: CI's lint job has none for
        // SVG.)
        function picture(url) { return url ? Qt.resolvedUrl("../assets/dialogs/app-store-badge.png") : "" }
        function funImage(url) { return "" }
        function pinFunImage(url, on) {}
        property var opened: []
        function openExternal(url) { opened = opened.concat([url]) }
    }
    QtObject {
        id: chatBackend
        property string customEmojiJson: ""
        property bool customEmojiCanAdd: false
        property bool customEmojiCanDelete: false
        property string funResultsJson: ""
        property var searched: []
        property int drawn: 0
        function loadCustomEmoji() {}
        function searchGifs(q) { searched = searched.concat([q]) }
        // (Nowhere to write: Done draws it, and says it wasn't saved.)
        function newPicturePath() { drawn++; return "/nonexistent/sticker.png" }
    }
    QtObject {
        id: settingsBackend
        property string settingsJson: ""
        function setting(key) { return "" }
        function setSetting(key, value) {}
    }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.FunPicker { id: picker; x: 100; y: 100 }
    SignalSpy { id: emoji; target: picker; signalName: "pickedEmoji" }
    SignalSpy { id: gifs; target: picker; signalName: "pickedGif" }
    SignalSpy { id: stickers; target: picker; signalName: "pickedSticker" }

    KeyTestCase {
        id: t
        name: "FunPickerKeys"

        readonly property string searchName: "Search for emoji, GIFs or stickers"
        function sticker(pack, i, more) { return Object.assign({ id: pack + i, title: pack + " " + i, category: pack, keywords: "", link: "l.png", preview: "p.png" }, more) }
        function pack(id) { return { id: id, title: "Pack " + id, header: "h.png", customizable: false } }
        function gif(i, h) { return { url: "g" + i, preview: "", title: "Gif " + i, width: 100, height: h || 100 } }
        function results(q, list) { chatBackend.funResultsJson = JSON.stringify({ query: q, items: list }) }
        function start(tab) {
            opener.forceActiveFocus()
            picker.open()
            tryVerify(() => picker.opened)
            onStop(searchName)
            if (!tab) return
            keyClick(Qt.Key_Backtab)
            on("All")
            for (let i = 0; i < 3 && focusName() !== tab; i++) keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            on(tab)
        }

        function init() {
            guard()
            picker.catalog = {
                statics: "", cdnVersion: 5, popular: [], defaultRecent: ["A0", "A1", "B0", "B1", "B2"],
                categories: ["A", "B", "C", "D", "E", "F"].map(pack),
                stickers: ["A", "B"].reduce((all, p) => all.concat(Array.from({ length: 30 }, (_, i) => sticker(p, i, p === "B" && i === 1 ? { template: "t.png" } : {}))), [])
            }
            results("", [gif(1), gif(2), gif(3), gif(4)])
            chatBackend.searched = []
            chatBackend.drawn = 0
            backend.opened = []
            picker.localeName = "en_US"
            emoji.clear(); gifs.clear(); stickers.clear()
        }
        function cleanup() {
            guarded()
            picker.close()
            tryVerify(() => !picker.visible)
        }

        function test_all_in_order() {
            start()
            tabs(["See all Emoji", "Emoji e1", "See all GIFs", "Gif 1", "See all Stickers", "A 0", "View Terms", "All"])
            keyClick(Qt.Key_Tab); onStop(searchName)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Right); on("Emoji e2")
            keyClick(Qt.Key_Return)
            compare(emoji.count, 1)
            compare(emoji.signalArguments[0][0], "e2")
            tryVerify(() => !picker.visible)
            onStop("opener")
        }
        function test_a_gif_and_a_sticker() {
            start()
            for (let i = 0; i < 4; i++) keyClick(Qt.Key_Tab)
            on("Gif 1")
            keyClick(Qt.Key_End); on("Gif 3")
            keyClick(Qt.Key_Space)
            compare(gifs.count, 1)
            compare(gifs.signalArguments[0][0].url, "g3")
            tryVerify(() => !picker.visible)
            start()
            for (let i = 0; i < 6; i++) keyClick(Qt.Key_Tab)
            on("A 0", "opened again it starts over")
            keyClick(Qt.Key_Right); on("A 1")
            keyClick(Qt.Key_Return)
            compare(stickers.count, 1)
            compare(stickers.signalArguments[0][0].id, "A1")
        }

        function test_the_tabs() {
            start()
            keyClick(Qt.Key_Backtab)
            on("All")
            keyClick(Qt.Key_Right); on("Emoji")
            compare(picker.tab, "all", "the arrows only move")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Left); on("All", "they stop at the end")
            keyClick(Qt.Key_End); on("Stickers")
            keyClick(Qt.Key_Space)
            compare(picker.tab, "stickers")
            on("Stickers", "the tab keeps the keyboard")
            keyClick(Qt.Key_Tab); onStop(searchName)
            keyClick(Qt.Key_Backtab); on("Stickers", "Tab lands on the open one")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Return)
            compare(picker.tab, "emoji")
            on("Emoji")
            keyClick(Qt.Key_Tab); onStop(searchName)
            tabs(["Customize default reactions", "Emoji e1"])
            // By the mouse the caret is in the search, as before.
            mouseClick(named(picker.contentItem, "All")[0])
            compare(picker.tab, "all")
            onStop(searchName)
        }
        function test_see_all() {
            start()
            tabs(["See all Emoji"])
            keyClick(Qt.Key_Return)
            compare(picker.tab, "emoji")
            onStop(searchName)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !picker.visible)
            start()
            tabs(["See all Emoji", "Emoji e1", "See all GIFs"])
            keyClick(Qt.Key_Space)
            compare(picker.tab, "gifs")
            onStop(searchName)
        }

        function test_gif_categories() {
            start("GIFs")
            keyClick(Qt.Key_Tab); onStop(searchName)
            tabs(["Trending"])
            keyClick(Qt.Key_Down); on("Greetings")
            keyClick(Qt.Key_Right); on("Perfect")
            chatBackend.searched = []
            keyClick(Qt.Key_Return)
            compare(chatBackend.searched, ["perfect"])
            on("Back", "its GIFs open on Back")
            // Two columns, each as tall as its pictures: 1 3 5 / 2 4.
            results("perfect", [gif(1, 100), gif(2, 300), gif(3, 100), gif(4, 100), gif(5, 100)])
            waitForPolish(top.Window.window)
            keyClick(Qt.Key_Tab); onStop(searchName)
            tabs(["Gif 1"])
            keyClick(Qt.Key_Down); on("Gif 3")
            keyClick(Qt.Key_Right); on("Gif 2", "the one beside it")
            keyClick(Qt.Key_Right); on("Gif 2")
            keyClick(Qt.Key_Down)
            const lower = focusName()
            keyClick(Qt.Key_Down); on(lower, "the column's end")
            keyClick(Qt.Key_Home); on("Gif 1")
            keyClick(Qt.Key_Up); on("Gif 1")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab); on("Back")
            keyClick(Qt.Key_Space)
            on("Perfect", "back on its category")
            compare(gifs.count, 0)
        }

        // Results that come in under the keyboard: it stays on its GIF, or goes
        // to the search when that is gone.
        function test_new_results() {
            start("GIFs")
            keyClick(Qt.Key_Tab)
            tabs(["Trending"])
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            results("reactions", [gif(1), gif(2), gif(3), gif(4)])
            keyClick(Qt.Key_Tab)
            tabs(["Gif 1"])
            keyClick(Qt.Key_Right); on("Gif 2")
            results("reactions", [gif(9), gif(1), gif(2), gif(3)])
            on("Gif 2")
            results("reactions", [gif(9), gif(1), gif(3)])
            onStop(searchName)
            keyClick(Qt.Key_Return)
            compare(gifs.count, 0, "a second Enter sends nothing")
        }

        function test_sticker_packs() {
            start("Stickers")
            keyClick(Qt.Key_Tab); onStop(searchName)
            tabs(["A 0", "See all Sticker Packs"])
            keyClick(Qt.Key_Tab); on("Pack A")
            keyClick(Qt.Key_End); on("Pack D")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Return)
            on("See all Sticker Packs", "more packs: the keyboard stays")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Down); on("Pack F")
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Right); on("Pack B")
            keyClick(Qt.Key_Return)
            compare(picker.openPack, "B")
            on("Back", "a pack opens on Back")
            keyClick(Qt.Key_Tab); onStop(searchName)
            tabs(["B 0"])
            keyClick(Qt.Key_End); on("B 29")
            const it = focused(), y = it.mapToItem(picker.contentItem, 0, 0).y
            verify(y >= 115 && y + it.height <= 485, "scrolled into sight: " + y)
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Return)
            compare(picker.openPack, "")
            on("Pack B")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Return)
            on("Back")
            keyClick(Qt.Key_Tab)
            tabs(["A 0"])
            compare(stickers.count, 0)
        }

        // A sticker with a caption of its own: the editor, and back.
        function test_the_caption_editor() {
            start("Stickers")
            keyClick(Qt.Key_Tab)
            tabs(["A 0"])
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right); on("B 1")
            keyClick(Qt.Key_Return)
            onStop("Caption")
            compare(stickers.count, 0)
            tabs(["Cancel"])
            keyClick(Qt.Key_Space)
            on("B 1", "Cancel: back on its sticker")
            keyClick(Qt.Key_Return)
            onStop("Caption")
            keyClick("x")
            // (Done waits for the sticker's picture.)
            tryVerify(() => named(picker.contentItem, "Done")[0].activeFocusOnTab)
            tabs(["Cancel", "Done"])
            keyClick(Qt.Key_Return)
            compare(chatBackend.drawn, 1)
            // (Twice with no events between: here the picture can't be saved,
            // so once it is drawn Done draws it again.)
            focused().Accessible.pressAction()
            focused().Accessible.pressAction()
            verify(chatBackend.drawn <= 2, "drawn once, however often")
            on("Done")
            for (let i = 0; i < 6 && focusName() !== "Back"; i++) keyClick(Qt.Key_Tab)
            on("Back")
            keyClick(Qt.Key_Return)
            on("B 1", "and Back")
        }

        function toTheTerms() {
            start()
            for (let i = 0; i < 7; i++) keyClick(Qt.Key_Tab)
            on("View Terms")
            compare(focused().Accessible.role, Accessible.Button, "a button, as in Teams")
        }
        readonly property string privacy: "/articles/360032872931-GIPHY-Privacy-Policy"
        readonly property string terms: "/articles/360020027752-GIPHY-User-Terms-of-Service"
        // Its two links are stops, round and round, and open GIPHY's pages.
        function test_the_terms() {
            toTheTerms()
            keyClick(Qt.Key_Return)
            on("Privacy Policy", "the first link has the keyboard")
            compare(focused().Accessible.role, Accessible.Link)
            tabs(["Terms of Service", "Privacy Policy"])
            keyClick(Qt.Key_Backtab); on("Terms of Service")
            keyClick(Qt.Key_Return)
            compare(backend.opened, ["https://support.giphy.com/hc/en-us" + terms])
            on("Terms of Service", "they stay open")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Space)
            compare(backend.opened.length, 2)
            compare(backend.opened[1], "https://support.giphy.com/hc/en-us" + privacy)
            keyClick(Qt.Key_Escape)
            on("View Terms", "Esc closes the terms alone")
            verify(picker.opened)
        }
        function test_the_terms_in_the_apps_language_data() {
            return [{ tag: "German", name: "de_DE", hc: "de-de" }, { tag: "no language", name: "C", hc: "en-us" },
                    { tag: "not a language", name: "de_DE\"><b>", hc: "en-us" }]
        }
        function test_the_terms_in_the_apps_language(d) {
            picker.localeName = d.name
            toTheTerms()
            keyClick(Qt.Key_Return)
            on("Privacy Policy")
            keyClick(Qt.Key_Return)
            compare(backend.opened, ["https://support.giphy.com/hc/" + d.hc + privacy])
            keyClick(Qt.Key_Escape)
            on("View Terms")
        }
        // Opened by the mouse the caret stays in the search.
        function test_the_terms_by_mouse() {
            start()
            const view = named(picker.contentItem, "View Terms")[0]
            mouseClick(view)
            onStop(searchName)
            const links = named(top.Overlay.overlay, "Terms of Service", Accessible.Link)
            compare(links.length, 1, "the terms are open")
            // (On its words: where it wraps, the middle of the box round all
            // its lines may be on other words.)
            mouseClick(links[0].children.find(c => c.border))
            compare(backend.opened, ["https://support.giphy.com/hc/en-us" + terms])
            onStop(searchName)
        }

        // A click on Back or a category leaves the caret in the search.
        function test_pages_by_mouse() {
            start("GIFs")
            keyClick(Qt.Key_Tab)
            tabs(["Trending"])
            waitForPolish(top.Window.window)
            mouseClick(named(picker.contentItem, "Reactions")[0])
            compare(picker.gifResultsOpen, true)
            onStop(searchName, "the category that had the keyboard is hidden")
            mouseClick(named(picker.contentItem, "Back")[0])
            compare(picker.gifResultsOpen, false)
            onStop(searchName)
        }
    }
}
