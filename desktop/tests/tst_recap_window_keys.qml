// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The recap window by keyboard (RecapWindow.qml, TASK-0857): the band, each
// row of pills, AI summary's topics and the template cards are one Tab stop
// each, the arrows only moving in them, Enter or Space pressing once; a
// template's Actions is a stop after its card; what goes away with the
// keyboard on it hands it on. Real key events, offscreen
// (tools/ci/qml-tests.sh).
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

    Component { id: windowComponent; Ost.RecapWindow { width: 1100; height: 760 } }

    KeyTestCase {
        id: walk
        name: "RecapWindowKeys"
        property var win: null
        property int home: 0
        property int attendance: 0

        /// A recap read: a recording, three topics (the second has no points), a task.
        function init() {
            guard()
            home = 0; attendance = 0
            win = windowComponent.createObject(null, { recap: { thread_id: "19:meeting@thread.v2", subject: "Weekly", item_id: "i" }, hasAttendance: true })
            // (The player is a web page: it stays unmade.)
            find(it => it.setSource !== undefined && it.player !== undefined).active = false
            win.goToChat.connect(() => home++)
            win.openAttendance.connect(() => attendance++)
            // (The keys go to the window the test case is in.)
            walk.parent = win.contentItem
            win.show()
            win.requestActivate()
            tryVerify(() => win.active)
            answer("open", { player: "https://example.com/p", audioRecap: true, transcript: [] })
            answer("extras", { clipchamp: "https://example.com/c", copilot: true, remainingDays: 9, file: { canEdit: true, name: "r.mp4" } })
            notes(["One", "Two", "Three"])
            backend.mockCalls = []
        }
        function cleanup() { guarded(); walk.parent = page; win.close() }
        function answer(what, v) { backend.eventsReply(win.tag + what, JSON.stringify(v)) }
        function notes(titles) {
            answer("ainotes", { notes: titles.map(t => ({ title: t, summary: "Summary", details: t === "Two" ? [] : [{ topic: "Point", text: "Text" }] })), tasks: [{ title: "Task", text: "Do it", owner: "Person One" }] })
        }
        function find(pred) {
            const go = it => { if (pred(it)) return it; for (const c of it.children) { const f = go(c); if (f) return f } return null }
            return go(win.contentItem)
        }
        function asked(kind) { return backend.mockCalls.filter(c => c[0] === "eventsRequest" && c[1] === kind) }
        /// The keyboard on the first of the window's own stops.
        function start() { find(it => it.Accessible.name === "Meeting Recaps").forceActiveFocus(Qt.TabFocusReason); on("Meeting Recaps") }
        /// On the chosen pill of the right-hand card.
        function startOnPills() { start(); tabs(["Audio recap", "Manage", "Speakers", "Attendance", win.rightPill === "AINotes" ? "AI summary" : win.rightPill]) }
        function along(names) { for (const n of names) { keyClick(Qt.Key_Right); on(n, "Right") } }

        function test_tab_order() {
            start()
            tabs(["Audio recap", "Manage", "Speakers", "Attendance", "AI summary", "Copy all", "Expand all", "One Summary", "Are these notes useful? Like", "Are these tasks useful? Like"])
            keyClick(Qt.Key_Backtab)
            on("Are these notes useful? Like")
        }
        // The AI summary's page scrolls to the stop the keyboard goes to
        // (FocusFollow): past thirty topics, the notes' Like is in sight.
        function test_the_summary_scrolls_to_the_keyboard() {
            notes(Array.from({ length: 30 }, (_, i) => "Topic " + i))
            start()
            tabs(["Audio recap", "Manage", "Speakers", "Attendance", "AI summary", "Copy all", "Expand all", "Topic 0 Summary", "Are these notes useful? Like"])
            const like = focused(), flick = (() => { let at = like.parent; while (at && !(at instanceof Flickable)) at = at.parent; return at })()
            // (The topics may be placed only now, after the keys.)
            verify(waitForPolish(win), "laid out")
            verify(flick && flick.contentHeight > flick.height * 2, "a page longer than its view")
            const y = like.mapToItem(flick, 0, 0).y
            verify(flick.contentY > 0 && y >= 0 && y + like.height <= flick.height + 0.5, "in sight: " + y + " of " + flick.height)
        }
        function test_home() {
            start()
            keyClick(Qt.Key_Return)
            compare(home, 1)
            keyClick(Qt.Key_Space)
            compare(home, 2)
        }
        function test_the_band() {
            start()
            tabs(["Audio recap"])
            along(["Share", "Open in Clipchamp", "Copilot", "More options"])
            keyClick(Qt.Key_Right)
            on("More options", "the end")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Left)
            on("Open in Clipchamp")
            keyClick(Qt.Key_Space)
            compare(backend.mockCalls.filter(c => c[0] === "openExternal"), [["openExternal", "https://example.com/c"]])
            keyClick(Qt.Key_Home)
            on("Audio recap")
        }
        // Its menu opens on the first choice, and Esc gives the focus back.
        function test_share() {
            start()
            tabs(["Audio recap"])
            along(["Share"])
            keyClick(Qt.Key_Return)
            tryVerify(() => focusName() !== "Share", 1000, "the menu has the keyboard")
            keyClick(Qt.Key_Escape)
            on("Share", "Esc")
            keyClick(Qt.Key_Space)
            tryVerify(() => focusName() !== "Share")
            keyClick(Qt.Key_Return)
            const dialog = win.shareDialogForTest()
            tryVerify(() => dialog.opened, 1000, "its first choice")
            onStop("Share access with")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dialog.visible)
            on("Share", "the dialog closed")
        }
        function test_manage() {
            start()
            tabs(["Audio recap", "Manage"])
            keyClick(Qt.Key_Return)
            tryVerify(() => focusName() !== "Manage", 1000, "the menu has the keyboard")
            keyClick(Qt.Key_Escape)
            on("Manage", "Esc")
        }
        // Teams' Speakers / Topics / Chapters: the arrows only move.
        function test_the_left_pills() {
            start()
            tabs(["Audio recap", "Manage", "Speakers"])
            along(["Topics", "Chapters"])
            compare(win.leftPill, "Speakers")
            keyClick(Qt.Key_Space)
            compare(win.leftPill, "Chapters")
            keyClick(Qt.Key_Left)
            on("Topics")
            tabs(["Attendance"])
            keyClick(Qt.Key_Backtab)
            on("Chapters", "back in, on the chosen one")
        }
        function test_attendance() {
            start()
            tabs(["Audio recap", "Manage", "Speakers", "Attendance"])
            keyClick(Qt.Key_Space)
            compare(attendance, 1)
        }
        function test_the_right_pills_and_the_hidden_one() {
            startOnPills()
            along(["Custom summary", "Mentions", "show 1 more items"])
            compare(win.rightPill, "AINotes", "the arrows only move")
            keyClick(Qt.Key_Return)
            tryVerify(() => focusName() !== "show 1 more items", 1000, "the menu has the keyboard")
            keyClick(Qt.Key_Return)
            tryCompare(win, "rightPill", "Transcript")
            on("show 1 more items", "chosen: back on it")
            keyClick(Qt.Key_Left)
            on("Transcript", "it took Mentions' place")
            keyClick(Qt.Key_Home)
            on("Notes")
            keyClick(Qt.Key_Return)
            compare(win.rightPill, "Notes")
            on("Notes")
        }
        // The pills are made once: one trading places keeps the keyboard.
        function test_a_pill_that_changes_keeps_the_keyboard() {
            startOnPills()
            along(["Custom summary", "Mentions"])
            win.pillForTest("Transcript")
            on("Transcript")
        }
        function test_the_topics() {
            startOnPills()
            tabs(["Copy all", "Expand all", "One Summary"])
            const open = () => JSON.parse(win.aiNotesForTest()).open
            keyClick(Qt.Key_Down)
            on("Three Summary", "Two has nothing to open")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Up)
            on("One Summary")
            compare(open(), false)
            keyClick(Qt.Key_Space)
            compare(open(), true, "both open")
            keyClick(Qt.Key_Space)
            compare(open(), false)
        }
        function test_copy_and_expand_all() {
            startOnPills()
            tabs(["Copy all"])
            keyClick(Qt.Key_Return)
            compare(backend.mockCalls.filter(c => c[0] === "copyText").length, 1)
            on("Copied to clipboard")
            keyClick(Qt.Key_Tab)
            on("Expand all")
            keyClick(Qt.Key_Space)
            on("Collapse all")
        }
        function test_like_and_dislike() {
            startOnPills()
            tabs(["Copy all", "Expand all", "One Summary", "Are these notes useful? Like"])
            along(["Are these notes useful? Dislike"])
            keyClick(Qt.Key_Return)
            const sent = backend.mockCalls.filter(c => c[0] === "requestFeedback")
            compare(sent.length, 1)
            compare(sent[0][1], "problem")
        }
        // Read again (the meeting's masking changed), the page goes: on to its pill.
        function test_loading_again() {
            startOnPills()
            tabs(["Copy all", "Expand all", "One Summary"])
            win.reloadForMasking()
            on("AI summary")
            answer("open", { player: "https://example.com/p", audioRecap: true, transcript: [] })
            notes(["One"])
            on("AI summary")
            tabs(["Copy all", "Expand all", "One Summary"])
            notes(["Other"])
            on("AI summary", "the topics made anew")
        }
        function test_add_notes_once() {
            win.pillForTest("Notes")
            startOnPills()
            tabs(["Add notes"])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(asked("recapNotes").length, 1, "not while they are made")
            on("Add notes")
            answer("notes", { error: "failed" })
            on("Add notes")
            keyClick(Qt.Key_Space)
            compare(asked("recapNotes").length, 2)
        }
        function templates(n) { answer("templates", { templates: Array.from({ length: n }, (x, i) => ({ id: "T" + i, name: "Mine " + i })) }) }
        /// On the first template card.
        function startOnCards(n) {
            win.pillForTest("CustomSummary")
            templates(n)
            start()
            tabs(["Audio recap", "Manage", "Speakers", "Attendance", "Custom summary", "Create template"])
            backend.mockCalls = []
        }
        function test_the_template_cards() {
            startOnCards(1)
            keyClick(Qt.Key_Right)
            on("Mine 0")
            compare(asked("recapSummary").length, 0, "the arrows only move")
            keyClick(Qt.Key_Space)
            compare(asked("recapSummary").length, 1)
            compare(win.summaryKey, "T0")
            answer("summary", { text: "Words" })
            on("Mine 0")
            tabs(["Actions"])
            compare(focused().Accessible.description, "Mine 0")
            tabs(["Copy all"])
            keyClick(Qt.Key_Return)
            compare(backend.mockCalls.filter(c => c[0] === "copyText"), [["copyText", "Words"]])
            keyClick(Qt.Key_Backtab)
            on("Mine 0")
        }
        function test_a_templates_actions() {
            startOnCards(1)
            along(["Mine 0"])
            tabs(["Actions"])
            keyClick(Qt.Key_Return)
            tryCompare(win, "menuFor", "T0")
            compare(asked("recapSummary").length, 0, "the card isn't pressed")
            tryVerify(() => focusName() !== "Actions", 1000, "the menu has the keyboard")
            keyClick(Qt.Key_Escape)
            on("Actions", "Esc")
            keyClick(Qt.Key_Space)
            tryCompare(win, "menuFor", "T0")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            onStop("Template name", "Rename")
            keyClick(Qt.Key_Escape)
            on("Actions", "the dialog closed")
        }
        function test_the_pages_of_templates() {
            startOnCards(3)
            keyClick(Qt.Key_End)
            on("Next templates")
            let n = 0
            while (focusName() === "Next templates" && n++ < 9) keyClick(Qt.Key_Return)
            on("Previous templates", "the last page: Next went")
            keyClick(Qt.Key_Right)
            verify(focusName() !== "Previous templates")
            compare(asked("recapSummary").length, 0)
            keyClick(Qt.Key_Left)
            on("Previous templates")
            while (focusName() === "Previous templates" && n++ < 19) keyClick(Qt.Key_Space)
            on("Next templates", "the first page: Previous went")
        }
        // A template deleted, from its own menu: on the next one's Actions,
        // which only opens a menu.
        function test_a_template_deleted() {
            startOnCards(2)
            along(["Mine 0"])
            tabs(["Actions"])
            answer("templates", { templates: [{ id: "T1", name: "Mine 1" }] })
            on("Actions")
            compare(focused().Accessible.description, "Mine 1")
        }
        // Its whole page of cards gone: not on a card, which asks for a
        // summary at once.
        function test_the_last_page_of_templates_goes() {
            startOnCards(3)
            keyClick(Qt.Key_End)
            for (let n = 0; focusName() === "Next templates" && n < 9; n++) keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Right)
            on("Project update")
            templates(2)
            on("Custom summary")
        }
        // The pane lies over the right side: what is under it is out of reach.
        function test_copilot() {
            start()
            tabs(["Audio recap"])
            along(["Share", "Open in Clipchamp", "Copilot"])
            keyClick(Qt.Key_Return)
            compare(win.copilotOpen, true)
            on("Copilot")
            tabs(["Manage", "Speakers", "Close Copilot"])
            keyClick(Qt.Key_Return)
            compare(win.copilotOpen, false)
            on("Copilot", "back on the band's button")
        }
        function test_the_mouse_takes_no_focus() {
            start()
            mouseClick(named(win.contentItem, "Topics")[0])
            compare(win.leftPill, "Topics")
            on("Meeting Recaps")
        }
    }
}
