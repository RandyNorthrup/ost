// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The recap window's right-hand card shows the pills that fit and lists the
// others under "+N" (pill_fit.mjs, TASK-1368). It showed four whatever their
// words: longer ones than English's ran under "+1" and out of the card, and
// where Custom summary did it couldn't be picked. The pills get words of many
// lengths here, as other languages have them.
Item {
    id: page
    width: 1200
    height: 800

    Ost.Theme { id: theme }
    // (The app's own font: how many pills fit goes by its widths.)
    FontLoader { source: "../assets/fonts/OSTSans-Regular.ttf" }
    FontLoader { source: "../assets/fonts/OSTSans-Semibold.ttf" }
    // (Main's shared web profile, which the window looks up; no web page is made here.)
    QtObject { id: webAppsProfile }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", shortDate: "M/d/yyyy" }) }) }
    SettingsBackend { id: settingsBackend }
    ChatBackend { id: chatBackend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: { Backends.core = backend; Backends.settings = settingsBackend; Backends.chat = chatBackend; Backends.files = filesBackend }

    Component { id: windowComponent; Ost.RecapWindow { width: 1283; height: 730 } }

    KeyTestCase {
        id: walk
        name: "RecapWindowPills"
        property var win: null
        /// The five pills of the card, in their order, and "+N".
        property var pills: []
        property var more: null

        function init() {
            guard()
            win = windowComponent.createObject(null, { recap: { thread_id: "19:meeting@thread.v2", subject: "Weekly", item_id: "i" } })
            // (The player is a web page: it stays unmade.)
            const player = it => { if (it.setSource !== undefined && it.player !== undefined) { it.active = false; return true } for (const c of it.children) if (player(c)) return true; return false }
            player(win.contentItem)
            // (The keys go to the window the test case is in.)
            walk.parent = win.contentItem
            win.show()
            win.requestActivate()
            tryVerify(() => win.active)
            backend.eventsReply(win.tag + "open", JSON.stringify({ player: "https://example.com/p", audioRecap: true, transcript: [] }))
            readPills()
        }
        function readPills() {
            const all = []
            const look = it => { if (it.isNew !== undefined && it.chevron !== undefined) all.push(it); for (const c of it.children) look(c) }
            look(win.contentItem)
            pills = all.filter(p => p.page !== undefined)
            more = all.find(p => p.chevron)
        }
        function cleanup() { guarded(); walk.parent = page; win.close(); win.destroy(); settingsBackend.mockReturns = ({}) }
        /// The pills' words get these lengths.
        function words(lengths) { pills.forEach((p, i) => p.label = "m".repeat(lengths[i])); waitForRendering(win.contentItem, 200) }
        function shown() { return pills.filter(p => p.visible).map(p => p.page.k) }
        function listed() { return Array.from({ length: more.menu.count }, (_, i) => more.menu.itemAt(i).text) }
        /// Every pill is whole in the card or in the menu, and the picked one shows.
        function allThere(what) {
            const card = more.parent, gone = pills.filter(p => !p.visible).map(p => p.page.t)
            verify(shown().includes(win.rightPill), what + ": the picked one shows, among " + shown())
            compare(more.visible, gone.length > 0, what + ": \"+N\" when something is left for it")
            compare(listed(), gone, what + ": the others are in the menu")
            if (more.visible) compare(more.label, "+" + gone.length, what)
            let end = 0
            for (const p of pills.filter(p => p.visible)) {
                const x = p.mapToItem(card, 0, 0).x
                verify(x >= end, what + ": " + p.page.k + " lies on the one before")
                end = x + p.width
            }
            verify(end <= (more.visible ? more.x : card.width - 3) + 0.5, what + ": they end at " + end + ", \"+N\" is at " + more.x + " of " + card.width)
        }

        function test_five_pills_in_their_order() {
            compare(pills.map(p => p.page.t), ["Notes", "AI summary", "Custom summary", "Mentions", "Transcript"])
            for (const p of pills) {
                win.pillForTest(p.page.k)
                waitForRendering(win.contentItem, 200)
                allThere("English, " + p.page.k + " picked")
                compare(more.label, "+1", "English, " + p.page.k + " picked")
                compare(listed(), [p.page.k === "Transcript" ? "Mentions" : "Transcript"])
                compare(JSON.parse(win.bandForTest()).pills, shown(), "what the harness reads")
            }
        }
        function test_words_of_any_length_data() {
            return [
                { tag: "short", words: [1, 1, 1, 1, 1], shown: 5 },
                { tag: "a long third", words: [5, 5, 24, 5, 5] },
                { tag: "a long second and third", words: [5, 24, 20, 5, 5] },
                { tag: "all long", words: [14, 14, 14, 14, 14] },
                { tag: "a long last", words: [4, 4, 4, 4, 24] }
            ]
        }
        function test_words_of_any_length(row) {
            words(row.words)
            for (const p of pills) {
                win.pillForTest(p.page.k)
                waitForRendering(win.contentItem, 200)
                allThere(row.tag + ", " + p.page.k + " picked")
            }
            if (row.shown) compare(shown().length, row.shown)
        }
        // Without the recording's card this one has the window's width.
        function test_a_wide_card() {
            backend.eventsReply(win.tag + "open", JSON.stringify({ recording: false, transcript: [] }))
            tryVerify(() => !win.recording)
            waitForRendering(win.contentItem, 200)
            compare(shown().length, 5)
            allThere("a wide card")
        }
        // The organization has turned Copilot off: no Custom summary, and no
        // empty pill in its place.
        function test_without_copilot_data() { return [{ tag: "a recording", recording: true }, { tag: "no recording", recording: false }] }
        function test_without_copilot(row) {
            cleanup()
            settingsBackend.mockReturns = ({ managedPolicyJson: JSON.stringify({ copilot: false }) })
            init()
            backend.eventsReply(win.tag + "open", JSON.stringify({ recording: row.recording, transcript: [] }))
            waitForRendering(win.contentItem, 200)
            readPills()
            compare(pills.map(p => p.label), ["Notes", "AI summary", "Mentions", "Transcript"])
            allThere(row.tag)
            compare(shown().length, 4)
        }
        // Picked in the menu it shows, and the keyboard is back on "+N".
        function test_pick_one_in_the_menu() {
            words([5, 5, 24, 5, 5])
            const names = listed()
            verify(names.length > 1)
            more.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            tryVerify(() => more.menu.opened)
            keyClick(Qt.Key_Return)
            tryVerify(() => !more.menu.visible)
            compare(pills.find(p => p.page.k === win.rightPill).page.t, names[0])
            waitForRendering(win.contentItem, 200)
            allThere("picked")
            tryVerify(() => more.activeFocus)
        }
        // A pill that goes under "+N" with the keyboard on it hands it on.
        function test_no_hidden_pill_keeps_the_keyboard() {
            words([5, 5, 5, 5, 24])
            const last = pills.filter(p => p.visible).pop()
            last.forceActiveFocus(Qt.TabFocusReason)
            win.pillForTest("Transcript")
            tryVerify(() => !last.visible)
            tryVerify(() => pills[4].activeFocus, 1000, "on the picked one")
        }
        function test_what_a_screen_reader_calls_it() {
            words([14, 14, 14, 14, 14])
            const n = listed().length
            verify(n > 1)
            compare(more.Accessible.name, "show " + n + " more items")
        }
    }
}
