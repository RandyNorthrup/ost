// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// TASK-0689: the search results' rows as Teams 26334 builds them: a file's
// age or day, a person's lines, marks and presence, and where a message was
// written. The rows are the real SearchView's. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me"; userName: "OST Test 1"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    CallBackend { id: callBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
        Backends.files = filesBackend
        Backends.call = callBackend
        Backends.appHost = appHostBackend
    }

    TestCase {
        name: "SearchRowLines"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Binding loop/

        function find(scope, pred) {
            if (!scope) return null
            if (pred(scope)) return scope
            const kids = scope.children || []
            for (let i = 0; i < kids.length; i++) {
                const f = find(kids[i], pred)
                if (f) return f
            }
            return null
        }
        function texts(scope, out) {
            out = out || []
            if (!scope || !scope.visible) return out
            if (typeof scope.text === "string" && scope.text) out.push(scope.text)
            const kids = scope.children || []
            for (let i = 0; i < kids.length; i++) texts(kids[i], out)
            return out
        }
        function makeView(tab, pageData, extra) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/SearchView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, Object.assign({ width: 916, height: 800, query: "ost", tab: tab }, extra || {}))
            verify(v)
            chatBackend.searchPageJson = JSON.stringify({ key: v.key, loading: false, page: pageData })
            tryVerify(() => v.rowsForTest().length > 0, 2000, "rows loaded for " + tab)
            waitForRendering(v)
            return v
        }

        function init() {
            failOnWarning(bad)
            theme.dark = false
            theme.highContrast = false
            chatBackend.peoplePresenceJson = "{}"
            chatBackend.mockCalls = []
            settingsBackend.mockReturns = ({ setting: "list" })
        }

        function findAll(scope, pred, out) {
            out = out || []
            if (!scope) return out
            if (pred(scope)) out.push(scope)
            const kids = scope.children || []
            for (let i = 0; i < kids.length; i++) findAll(kids[i], pred, out)
            return out
        }
        // A page with only what a test gives it.
        function pageOf(parts) {
            return Object.assign({ terms: ["ost"], people: [], chats: [], channels: [], events: [],
                messages: { hits: [] }, files: { hits: [] }, images: { hits: [] } }, parts)
        }
        function plain(t) { return theme.plain(t) }

        readonly property int day: 86400000
        function file(id, action, by, ago, dated) {
            return { id: id, file_name: id + ".docx", file_type: "docx", file_action: action, file_by: by,
                file_when: new Date(Date.now() - ago).toISOString(), file_dated: dated, file_unredeemed: true, text: "", url: "https://x/" + id }
        }
        function test_a_files_line_says_how_long_ago_or_the_day() {
            const past = 400 * day, then = new Date(Date.now() - past)
            const p = pageOf({ files: { hits: [
                file("moment", "Shared", "OST Test 2", 5000, false),
                file("hours", "Shared", "OST Test 2", 5 * 3600000 + 50 * 60000, false),
                file("yesterday", "Created", "OST Test 3", 47 * 3600000, false),
                file("days", "Modified", "OST Test 1", 14 * day + 18 * 3600000, false),
                file("almost", "Modified", "OST Test 1", 29 * day + 22 * 3600000, false),
                file("year", "Created", "OST Test 3", past, false),
                file("dated", "Modified", "OST Test 1", past, true)
            ] } })
            const v = makeView("files", p)
            const line = t => texts(v).indexOf(t) >= 0
            tryVerify(() => line("Modified by OST Test 1 14 days ago"), 2000, "the cards are drawn: " + JSON.stringify(texts(v)))
            const date = theme.fmtDate(then, "MMMM d, yyyy")
            const want = ["Shared by OST Test 2 a few seconds ago", "Shared by OST Test 2 5 hours ago", "Created by OST Test 3 Yesterday",
                "Modified by OST Test 1 29 days ago", "Created by OST Test 3 on " + date,
                "Modified by OST Test 1 on " + (then.getMonth() + 1) + "/" + then.getDate() + "/" + then.getFullYear()]
            for (const w of want) verify(line(w), w + " in " + JSON.stringify(texts(v)))

            // The grid gives every file its age, dated or not.
            settingsBackend.mockReturns = ({ setting: "grid" })
            const g = makeView("files", p)
            tryVerify(() => texts(g).indexOf("14 days ago") >= 0, 2000, "the tiles are drawn: " + JSON.stringify(texts(g)))
            compare(texts(g).filter(t => t === "on " + date).length, 2)
        }

        readonly property var folk: [
            { mri: "8:orgid:p2", name: "OST Test 2", alias: "ost-test2", mail: "ost-test2@example.test", phone: "", guest: false, title: "", department: "", office: "" },
            { mri: "8:orgid:g2", name: "OST Guest 02", alias: "", mail: "ostguest02@example.test", phone: "", guest: true, title: "", department: "", office: "" },
            { mri: "8:orgid:r1", name: "OST Room", alias: "ost-room", mail: "ost-room@example.test", phone: "", guest: false, title: "", department: "", office: "OST lab" },
            { mri: "8:orgid:l1", name: "OST Lead", alias: "lead", mail: "lead@example.test", phone: "+1 555 0100", guest: false, title: "Lead", department: "R&D <b>", office: "OST lab" }
        ]
        function test_a_persons_card_has_teams_lines_marks_and_presence() {
            const v = makeView("people", pageOf({ people: folk }))
            const cards = () => findAll(v, it => it.visible && it.p !== undefined && it.row !== undefined)
            tryVerify(() => cards().length === folk.length, 2000, "the cards are drawn")
            // Everyone on the page is asked for once.
            const calls = chatBackend.mockCalls.filter(c => c[0] === "loadPresences")
            compare(calls.length, 1, JSON.stringify(calls))
            compare(JSON.parse(calls[0][1]).sort(), folk.map(p => p.mri).sort())
            chatBackend.peoplePresenceJson = JSON.stringify({ "8:orgid:p2": "Available", "8:orgid:r1": "Busy" })

            const card = mri => cards().find(c => c.p.mri === mri)
            const surface = c => find(c, it => it.objectName === "search-card")
            const presence = c => find(c, it => it.photoId === c.p.mri).presence
            const guest = c => find(c, it => it.name === "guest-16-filled").visible
            const lines = c => findAll(c, it => it.visible && it.parts !== undefined && it.shown !== undefined && it.shown.length > 0)
            const bars = l => findAll(l, it => it.visible && it.width === 1 && it.height === 16)
            const said = l => findAll(l, it => it.visible && it.textFormat === Text.RichText)

            const one = card("8:orgid:p2")
            fuzzyCompare(surface(one).height, 79.6, 0.01)
            compare(presence(one), "Available")
            verify(!guest(one))
            compare(lines(one).length, 1)
            compare(said(lines(one)[0]).map(t => plain(t.text)), ["ost-test2", "ost-test2@example.test"])
            for (const t of said(lines(one)[0])) verify(/<span[^>]*>ost<\/span>-test2/.test(t.text), "the term is marked: " + t.text)
            // Teams' bar: 1 px, 10 px from the text on either side.
            const bar = bars(lines(one)[0])
            compare(bar.length, 1)
            const texts2 = said(lines(one)[0]), barX = bar[0].mapToItem(one, 0, 0).x
            fuzzyCompare(barX - (texts2[0].mapToItem(one, 0, 0).x + texts2[0].width), 10, 1.01)
            fuzzyCompare(texts2[1].mapToItem(one, 0, 0).x - barX - 1, 10, 0.01)
            compare(String(bar[0].color), String(theme.stroke))

            const visitor = card("8:orgid:g2")
            verify(guest(visitor), "the guest's mark")
            compare(said(lines(visitor)[0]).length, 1, "a guest's address alone")
            compare(bars(lines(visitor)[0]).length, 0)
            compare(visitor.Accessible.name, "OST Guest 02")
            compare(visitor.Accessible.description, "Guest, ostguest02@example.test")

            const room = card("8:orgid:r1")
            fuzzyCompare(surface(room).height, 99.6, 0.01)
            compare(presence(room), "Busy")
            verify(texts(room).indexOf("OST lab") >= 0)

            // Title and department, then alias, address and phone, then the
            // office: three lines that don't run into each other.
            const lead = card("8:orgid:l1")
            fuzzyCompare(surface(lead).height, 119.2, 0.01)
            const both = lines(lead)
            compare(both.map(l => said(l).map(t => plain(t.text))), [["Lead", "R&D <b>"], ["lead", "lead@example.test", "+1 555 0100"]])
            const office = find(lead, it => it.visible && it.text === "OST lab")
            verify(both[1].y >= both[0].y + 16 && office.y >= both[1].y + 16)
            compare(lead.Accessible.name, "OST Lead")
        }
        function test_a_long_line_is_cut_short_inside_the_card() {
            const address = "ost" + "x".repeat(300) + "@example.test"
            const v = makeView("people", pageOf({ people: [Object.assign({}, folk[0], { name: "OST " + "y".repeat(300), mail: address, guest: true })] }))
            let card = null
            tryVerify(() => (card = find(v, it => it.visible && it.p !== undefined && it.row !== undefined)) !== null)
            const surface = find(card, it => it.objectName === "search-card")
            const right = it => it.mapToItem(surface, it.width, 0).x
            const line = find(card, it => it.visible && it.parts !== undefined && it.shown !== undefined && it.shown.length > 1)
            verify(right(line) <= surface.width - 16 + 1, "the address: " + right(line) + " of " + surface.width)
            verify(line.shown[1].endsWith("\u2026"), line.shown[1])
            verify(right(find(card, it => it.name === "guest-16-filled")) <= surface.width - 16 + 1, "the guest's mark stays in the card")
        }
        function test_the_all_tabs_people_have_their_presence() {
            const v = makeView("all", pageOf({ people: folk }))
            chatBackend.peoplePresenceJson = JSON.stringify({ "8:orgid:p2": "Available" })
            const picture = () => find(v, it => it.visible && it.photoId === "8:orgid:p2")
            tryVerify(() => !!picture() && picture().presence === "Available")
        }

        // Every hairline of the page and its cards stands out from what is
        // under it, High contrast's black included.
        function test_lines_show_in_high_contrast() {
            theme.dark = true
            theme.highContrast = true
            const v = makeView("messages", pageOf({ messages: { total: 1, hits: [{ id: "m", thread: "19:x@thread.v2", sender_name: "OST Test 2", sender_mri: "8:orgid:p2", text: "OST", time: "2026-12-10T10:00:00Z" }] } }))
            const thin = it => it.visible && it.color !== undefined && it.border !== undefined && it.width > 0 && it.height > 0 && (it.height === theme.tableBorder || it.width === theme.tableBorder)
            tryVerify(() => findAll(v, thin).length >= 3, 2000, "the page's lines are drawn: " + findAll(v, thin).length)
            for (const l of findAll(v, thin)) compare(String(l.color), "#ffffff", "at " + l.y + ", " + l.width + " by " + l.height)
        }

        function test_a_message_says_which_chat_it_is_from() {
            const chats = [
                { id: "19:grp1@thread.v2", name: "OST picture", named: true, isGroup: true, memberNames: ["OST Test 1", "Ann Lee"], memberCount: 2 },
                { id: "19:grp2@thread.v2", name: "Ann, Bob, +2", named: false, isGroup: true, memberNames: ["OST Test 1", "Ann Lee", "Bob Ray", "Cy Fox", "Di Orr"], memberCount: 5 },
                { id: "19:me_p2@unq.gbl.spaces", name: "OST Test 2", named: false, isGroup: false, peerMri: "8:orgid:p2" },
                { id: "19:meeting_a@thread.v2", name: "OST weekly", named: true, isGroup: true, memberNames: ["OST Test 1", "Ann Lee", "Bob Ray"], memberCount: 3 },
                { id: "19:meeting_b@thread.v2", name: "OST Test 1", named: false, isGroup: true, memberNames: ["OST Test 1"], memberCount: 1 },
                { id: "19:grp3@thread.v2", name: "OST <i>x</i>", named: true, isGroup: true, memberNames: ["OST Test 1"], memberCount: 4 }
            ]
            const hit = (id, thread, mri) => ({ id: id, thread: thread, sender_name: "OST Test 2", sender_mri: mri || "8:orgid:p2", text: "OST", time: "2026-12-10T10:00:00Z" })
            const hits = [hit("named", "19:grp1@thread.v2"), hit("unnamed", "19:grp2@thread.v2"), hit("direct", "19:me_p2@unq.gbl.spaces", "8:orgid:me"),
                hit("meeting", "19:meeting_a@thread.v2"), hit("alone", "19:meeting_b@thread.v2"), hit("unknown", "19:grp3@thread.v2"), hit("unlisted", "19:gone@thread.v2")]
            const v = makeView("messages", pageOf({ messages: { total: hits.length, hits: hits } }), { chats: chats, height: 2000 })
            const cards = () => findAll(v, it => it.visible && it.h !== undefined && it.row !== undefined)
            tryVerify(() => cards().length === hits.length, 2000, "the cards are drawn")
            const look = id => {
                const c = cards().find(c => c.h.id === id)
                const pic = find(c, it => it.size === 20 && it.photoId !== undefined)
                const line = findAll(c, it => it.visible && it.y === 17 && typeof it.text === "string").map(t => t.textFormat === Text.StyledText ? plain(t.text) : t.text)
                const bar = findAll(c, it => it.visible && it.width === 1 && it.height === 12).length
                return { line: line, bar: bar, photo: pic.photoId, group: pic.group, meeting: pic.meeting }
            }
            // (The runner has no catalogue, so Teams' forms for nobody, one or
            // two others read as the longest one, its names filled in.)
            compare(JSON.stringify(look("named")), JSON.stringify({ line: ["OST picture", "You, Ann, %2%3"], bar: 1, photo: "chat:19:grp1@thread.v2", group: true, meeting: false }))
            compare(JSON.stringify(look("unnamed")), JSON.stringify({ line: ["You, Ann, Bob, +2"], bar: 0, photo: "chat:19:grp2@thread.v2", group: true, meeting: false }))
            compare(JSON.stringify(look("direct")), JSON.stringify({ line: ["OST Test 2"], bar: 0, photo: "8:orgid:p2", group: false, meeting: false }))
            compare(JSON.stringify(look("meeting")), JSON.stringify({ line: ["OST weekly", "You, Ann, Bob%3"], bar: 1, photo: "", group: false, meeting: true }))
            compare(JSON.stringify(look("alone")), JSON.stringify({ line: ["You, %1, %2%3"], bar: 0, photo: "", group: false, meeting: true }))
            // Its people aren't known yet: the title alone, its markup as text.
            compare(JSON.stringify(look("unknown")), JSON.stringify({ line: ["OST <i>x</i>"], bar: 0, photo: "chat:19:grp3@thread.v2", group: true, meeting: false }))
            compare(JSON.stringify(look("unlisted")), JSON.stringify({ line: ["OST Test 2"], bar: 0, photo: "chat:19:gone@thread.v2", group: true, meeting: false }))

            // The authors are asked for once, and show it.
            const calls = chatBackend.mockCalls.filter(c => c[0] === "loadPresences")
            compare(calls.length, 1)
            compare(JSON.parse(calls[0][1]).sort(), ["8:orgid:me", "8:orgid:p2"])
        }
    }
}
