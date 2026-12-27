// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --draft-picture-test
// harness-no-account: --draft-picture-test => DRAFTPIC-DONE 0
//
// A test-harness mode (TASK-0866). Only test-harness builds have it
// (desktop/build.rs). HarnessTimers.qml makes it when the run has one of the
// flags above, in its own context: harness.<name>, HarnessTimers.qml's ids
// and Main.qml's (window, backend, ...) are in scope here.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --draft-picture-test (TASK-1003, no account needed): a box that holds
    // a pasted picture, a sticker or a GIF and nothing else keeps it through
    // a real restart, by the drafts file. One run plays both starts: the
    // first puts one in each chat's box, leaves the last chat open and
    // restarts OST (restartApp: the same process, the same home); the second
    // finds each back in its box, checks what Send would send, removes the
    // drafts and quits. A draft of its own (`mark`) tells the starts apart,
    // so a picture that was lost can't restart it again. Logs DRAFTPIC
    // <start> <tag> <box>, then "DRAFTPIC-DONE <failures>".
    Timer {
        running: Qt.application.arguments.indexOf("--draft-picture-test") >= 0
        interval: 500; repeat: true
        property int step: 0
        property int fails: 0
        property bool second: false
        property bool drawn: false
        readonly property string mark: "19:ost-draftpic-mark@thread.v2"
        // The picture: the window's own, in the run's folder.
        readonly property string file: (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/draft-picture.png"
        readonly property var puts: [
            { tag: "pasted", chat: "19:ost-draftpic-a@thread.v2", m: { kind: "pasted", src: "file://" + file, path: "file://" + file, title: "image", width: 60, height: 40 } },
            { tag: "sticker", chat: "19:ost-draftpic-b@thread.v2", m: { kind: "sticker", src: "file://" + file + "?sticker", title: "Hello", url: "https://example.com/hello.png", width: 180, height: 180 } },
            { tag: "gif", chat: "19:ost-draftpic-c@thread.v2", m: { kind: "gif", src: "file://" + file + "?a=1&b=2", title: "Wave", url: "https://example.com/wave.gif", width: 200, height: 100 } }
        ]
        function fail(why) { fails++; console.warn("DRAFTPIC-FAIL", why) }
        function check(start, put) {
            const st = conversation.composeState()
            console.warn("DRAFTPIC", start, put.tag, JSON.stringify({ text: st.text, media: st.media.map(m => m.src), lost: st.picturesLost }))
            if (st.text !== "\uFFFC") fail(start + ": " + put.tag + ": the box isn't the picture alone")
            if (st.media.length !== 1 || st.media[0].src !== put.m.src || st.media[0].kind !== put.m.kind) fail(start + ": " + put.tag + ": not its picture")
            if (st.picturesLost || st.formatted.indexOf("<img") < 0) fail(start + ": " + put.tag + ": Send wouldn't send it")
        }
        onTriggered: {
            const c = conversation.composeForTest()
            if (step === 0) {
                second = chatBackend.draftJson(mark) !== ""
                if (!second) window.contentItem.grabToImage(r => { r.saveToFile(file); drawn = true })
                step = 1
            } else if (!second) {
                // The first start: each in its chat's box, then restarted
                // from the last one's.
                if (step === 1 && !drawn) return
                const i = step - 1
                if (i < puts.length) {
                    chatBackend.selectChat(puts[i].chat, "A")
                    if (c.plainText() !== "") fail("first: " + puts[i].tag + ": the last chat's picture is in its box")
                    c.insertMedia(puts[i].m)
                    check("first", puts[i])
                    step++
                } else {
                    // (Its own save while it's open, as any draft's.)
                    if (chatBackend.draftJson(puts[puts.length - 1].chat) === "" && step++ < 20) return
                    stop()
                    if (fails) { console.warn("DRAFTPIC-DONE", fails); Qt.quit(); return }
                    chatBackend.saveDraft(mark, "restarted", "", "[]")
                    backend.restartApp()
                }
            } else {
                const i = step - 1
                if (i < puts.length) {
                    chatBackend.selectChat(puts[i].chat, "A")
                    check("second", puts[i])
                    step++
                    return
                }
                stop()
                chatBackend.selectChat(mark, "A")
                for (const p of puts) chatBackend.setDraft(p.chat, "")
                c.clear(); chatBackend.setDraft(mark, "")
                console.warn("DRAFTPIC-DONE", fails)
                Qt.quit()
            }
        }
    }
    ]
}
