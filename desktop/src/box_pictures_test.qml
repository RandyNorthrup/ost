// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop

// --box-pictures-test (src/box_pictures_test.rs fills in %DIR%, %OWN%,
// %EMOJI%, %STICKER%, %WAIT%): one message box per kind of picture it can
// hold, put in the way the app does it, and each box's text saved as a
// picture. One more holds an emoji whose picture never comes: its text
// stays, takes more, and the message goes with the emoji in it. Exits 0
// once all are saved (5: that box is wrong); the Rust side looks at them.
Window {
    id: window
    width: 700; height: 1400; visible: true
    Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }

    readonly property var emoji: ({ src: "%EMOJI%", kind: "emoji", id: "smile", title: "Smile", unicode: "\u{1F642}" })
    readonly property var sticker: ({ src: "%STICKER%", kind: "sticker", url: "%STICKER%", title: "Sticker" })
    readonly property var custom: ({ src: "%OWN%", kind: "custom", id: "ost;doc-1", title: "ost", url: "" })
    readonly property var gone: Object.assign({}, emoji, { src: "https://statics.teams.cdn.office.net/ost-no-such-picture.png" })
    function edited(m, w, h) {
        return { id: "1", edit_media: [m], edit_html: "<p>words <img src=\"" + theme.esc(m.src) + "\" width=\"" + w + "\" height=\"" + h + "\"></p>" }
    }
    // A draft as the box kept it, from the box that `m` was picked into.
    function drafted(from) { const d = from.draftState(); from.clear(); return d }
    readonly property var kinds: [
        ["emoji", b => b.insertMedia(window.emoji)],
        ["custom", b => b.insertMedia(window.custom)],
        ["sticker", b => b.insertMedia(window.sticker)],
        ["pasted", b => b.pictureForTest("%OWN%", 40, 30)],
        ["draft-emoji", b => { b.insertText("words "); b.insertMedia(window.emoji); b.setDraftState(window.drafted(b)) }],
        ["draft-sticker", b => { b.insertText("words "); b.insertMedia(window.sticker); b.setDraftState(window.drafted(b)) }],
        ["edit-emoji", b => b.setMessage(window.edited(Object.assign({}, window.emoji, { src: "%OWN%" }), 20, 20))],
        ["edit-sticker", b => b.setMessage(window.edited(window.sticker, 180, 180))],
        ["edit-picture", b => b.setMessage(window.edited({ src: "%OWN%", kind: "image" }, 40, 30))],
    ]
    Column {
        Repeater {
            id: boxes
            model: window.kinds.length
            ComposeBox { width: 600 }
        }
        Repeater { id: lost; model: 1; ComposeBox { width: 600 } }
        // (A conflicting draft's preview: a Text, not an editor.)
        Text {
            id: preview
            textFormat: Text.RichText
            function ostPicture(url) { return backend.boxPicture(url) }
            text: '<p>words <img src="%STICKER%" width="180" height="180"></p>'
        }
    }
    Component.onCompleted: {
        for (let i = 0; i < boxes.count; ++i) window.kinds[i][1](boxes.itemAt(i))
        lost.itemAt(0).insertText("words ")
        lost.itemAt(0).insertMedia(window.gone)
        shoot.start()
    }
    // What Send takes from a box: its text's HTML and the pictures in it.
    function lostGoes() {
        const b = lost.itemAt(0)
        b.insertText(" more")
        const text = b.plainText(), html = b.formattedText()
        const at = html.indexOf(window.gone.src)
        const ok = text.startsWith("words") && text.endsWith("more") && b.mediaInUse().length === 1
            && at > html.indexOf("words") && html.indexOf("more") > at
        console.warn("BOXPICTURES lost", ok ? "goes" : "WRONG", JSON.stringify([text, html, b.mediaInUse()]))
        return ok
    }
    property bool lostOk: false
    property int left: kinds.length + 1
    function save(item, kind) {
        const asked = item.grabToImage(r => {
            if (!r.saveToFile("%DIR%/" + kind + ".png")) console.warn("BOXPICTURES not saved", kind)
            if (--window.left === 0) Qt.exit(window.lostOk ? 0 : 5)
        })
        if (!asked) console.warn("BOXPICTURES not grabbed", kind)
    }
    Timer {
        id: shoot
        interval: %WAIT%
        onTriggered: {
            for (let i = 0; i < boxes.count; ++i) window.save(boxes.itemAt(i).editor, window.kinds[i][0])
            window.save(preview, "preview")
            window.lostOk = window.lostGoes()
        }
    }
    Timer { interval: %WAIT% + 20000; running: true; onTriggered: Qt.exit(4) }
}
