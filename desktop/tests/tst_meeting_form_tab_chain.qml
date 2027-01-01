// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A new meeting filled in with the keyboard alone (TASK-1095). Teams 26334's
// New meeting (TASK-0857's walk, 2026-12-24): from Add title, Tab goes
// through the attendees, the date and time, the location and the Teams
// meeting switch into the body; in the body Tab and Ctrl+Tab type a tab,
// Shift+Tab goes back to the switch and F6 is the window's. OST's form in
// that order for every control it shows, then the format buttons, Send or
// Save, Close, the tabs, the command bar and the options pane (not read in
// Teams: as they show). Every stop that isn't a text field shows a focus
// outline and works with Enter and Space; a list opened from the chain
// closes on Esc, the form stays and the focus goes back to its opener.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1584
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: Backends.core = backend

    // The window's F6 (Main.qml's: section_cycle).
    property int f6: 0
    Shortcut { sequences: ["F6", "Shift+F6"]; onActivated: root.f6++ }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    TestCase {
        name: "MeetingFormTabChain"
        when: windowShown

        property var form: null

        function init() {
            root.f6 = 0
            view.formOpen = true
            form = view.needForm()
            form.openNew(new Date(2026, 11, 31, 10, 0), [], null)
            waitForRendering(form)
        }
        function cleanup() {
            if (form) { form.targetCalendars = []; form.paneOpen = false; form.tab = "Details"; form.teamsPage = false; form.addedTabs = [] }
            view.formOpen = false
        }

        function focused() { return root.Window.activeFocusItem }
        // The name a screen reader says at the stop: the focused item's,
        // or its nearest named parent's.
        function named(it) {
            for (let p = it || focused(); p; p = p.parent)
                if (p.Accessible && p.Accessible.name) return p.Accessible.name
            return ""
        }
        function within(it, o) { for (let p = it; p; p = p.parent) if (p === o) return true; return false }
        function byName(name) {
            const seen = []
            const walk = it => {
                if (!it || seen.indexOf(it) >= 0) return null
                seen.push(it)
                if (it.visible === false) return null
                if (it.Accessible && it.Accessible.name === name && it.width > 0) return it
                const d = it.children || []
                for (let i = 0; i < d.length; i++) { const f = walk(d[i]); if (f) return f }
                return null
            }
            return walk(form)
        }
        function isText(it) { const s = String(it); return s.indexOf("QQuickTextInput") === 0 || s.indexOf("QQuickTextEdit") === 0 }
        // Every visible control of the form a pointer can use: an item a
        // screen reader calls a button, switch, list, link, tab or field,
        // and every text field (not a popup's, not the Outlook page's).
        function operable() {
            const out = [], seen = []
            const roles = [Accessible.Button, Accessible.CheckBox, Accessible.ComboBox, Accessible.Link, Accessible.PageTab, Accessible.RadioButton]
            const walk = it => {
                if (!it || seen.indexOf(it) >= 0 || it.visible === false) return
                seen.push(it)
                const r = it.Accessible ? it.Accessible.role : -1
                const off = it.enabledState === false || (isText(it) && it.readOnly)
                if ((roles.indexOf(r) >= 0 || isText(it)) && !off && it.width > 0 && it.height > 0) out.push(it)
                const d = it.children || []
                for (let i = 0; i < d.length; i++) walk(d[i])
            }
            walk(form)
            return out
        }
        // A screen reader hears each stop as one: a role, a name, and that
        // it takes the focus.
        function heardAsStops(stops) {
            const unsaid = stops.filter(s => !s.Accessible || !s.Accessible.role || !s.Accessible.name || !s.Accessible.focusable)
            compare(unsaid.map(x => named(x) + " [role " + (x.Accessible ? x.Accessible.role : "none") + ", name '" + (x.Accessible ? x.Accessible.name : "")
                               + "', focusable " + (x.Accessible ? x.Accessible.focusable : "?") + ", " + String(x).split("(")[0] + "]"),
                    [], "every stop has a role, a name and focusable")
        }
        // Tab (or Shift+Tab) `n` times, each stop's name.
        function walkKeys(mods, n) {
            const out = []
            for (let i = 0; i < n; i++) { keyClick(Qt.Key_Tab, mods); out.push(named()) }
            return out
        }
        function title() { const t = byName("Add title"); t.forceActiveFocus(); compare(named(), "Add title"); return t }

        // #1: from Add title, Tab in Teams' order into the body.
        function test_tab_goes_through_the_form_in_teams_order() {
            title()
            compare(walkKeys(Qt.NoModifier, 11), ["Add required attendees", "+ Optional", "Start date", "Start time", "End date", "End time", "All day",
                                                  "Recurrence", "Add channel", "Add location", "Online meeting"], "Teams' order, OST's own controls where they show")
            keyClick(Qt.Key_Tab)
            compare(named(), "Type details for this new meeting", "the body")
        }

        // #1, #5: Shift+Tab walks the same chain back from Add title, round
        // the whole form (the buttons, tabs, bar and pane, the body's format
        // buttons, the body, the fields), and Tab walks it forwards from
        // the buttons; every visible control is on it.
        function test_the_chain_both_ways_reaches_every_control() {
            title()
            const back = []
            for (let i = 0; i < 80; i++) {
                keyClick(Qt.Key_Tab, Qt.ShiftModifier)
                if (named() === "Add title") break
                back.push(focused())
            }
            compare(named(), "Add title", "round to the title: " + back.map(x => named(x)).join(" < "))
            const names = back.map(x => named(x))
            const at = n => names.indexOf(n)
            verify(at("Online meeting") > at("Type details for this new meeting"), "the switch before the body")
            verify(at("Type details for this new meeting") > at("Bold"), "the body before its format buttons")
            verify(at("Bold") > at("Add an agenda") && at("Add an agenda") > at("Save"), "the format buttons, Add an agenda, then the form's buttons")
            verify(at("Save") > at("Close") && at("Close") > at("Details"), "Save, Close, then the tabs")
            verify(at("Details") > at("Show as: Busy"), "then the command bar")
            // Forwards from Save: the same stops the other way.
            byName("Save").forceActiveFocus()
            const fwd = [named()]
            for (let i = 0; i < 80 && named() !== "Add title"; i++) { keyClick(Qt.Key_Tab); fwd.push(named()) }
            compare(fwd[fwd.length - 1], "Add title")
            const tail = names.slice(0, names.indexOf("Save") + 1).reverse()
            compare(fwd.slice(0, -1), tail, "forwards from Save, the chain back reversed")
            // Every visible, operable control: a stop, or inside one.
            const stops = back.concat([byName("Add title")])
            const missing = operable().filter(it => !stops.some(s => s === it || within(it, s)))
            compare(missing.map(x => named(x) || String(x)), [], "every control the form shows is on the chain")
            heardAsStops(stops)
        }

        // #5: with attendees (their chips and the suggested times), a
        // location and the optional field, every control is still on it.
        function test_with_attendees_and_a_place_every_control_is_on_the_chain() {
            form.openNew(new Date(2026, 11, 31, 10, 0), [{ address: "a@example.com", name: "Ann" }, { address: "b@example.com", name: "Ben" }], null)
            form.showOptional = true
            const loc = byName("Add location")
            loc.forceActiveFocus()
            loc.text = "Room 1"
            keyClick(Qt.Key_Return)
            waitForRendering(form)
            title()
            const stops = [focused()]
            for (let i = 0; i < 100; i++) { keyClick(Qt.Key_Tab, Qt.ShiftModifier); if (named() === "Add title") break; stops.push(focused()) }
            compare(named(), "Add title", "round")
            const names = stops.map(x => named(x))
            const fwd = names.slice(1).reverse()
            compare(fwd.slice(0, fwd.indexOf("Type details for this new meeting") + 1),
                    ["Remove Ann", "Remove Ben", "Add required attendees", "Add optional attendees", "Start date", "Start time", "End date", "End time", "All day",
                     "10:00 AM-10:30 AM", "9:30 AM-10:00 AM", "10:30 AM-11:00 AM", "Recurrence", "Add channel", "Remove Room 1", "Add location", "Online meeting",
                     "Type details for this new meeting"], "the chips in their field, the suggested times after the times, the place before the location field")
            const missing = operable().filter(it => !stops.some(s => s === it || within(it, s)))
            compare(missing.map(x => named(x) || String(x)), [], "every control the form shows is on the chain")
            heardAsStops(stops)
        }

        // #2: each stop that isn't a text field shows a focus outline while
        // it has the focus, and only then.
        function test_buttons_switches_and_lists_show_a_focus_outline() {
            title()
            const seen = []
            for (let i = 0; i < 80; i++) {
                keyClick(Qt.Key_Tab, Qt.ShiftModifier)
                const f = focused()
                if (named() === "Add title") break
                if (isText(f)) continue
                const ring = ringOf(f)
                verify(ring, named(f) + " has a focus outline")
                seen.push(named(f))
            }
            verify(seen.length > 20, "outlines checked: " + seen.length)
            byName("Add title").forceActiveFocus()
            verify(!ringOf(byName("All day")), "no outline without the focus")
        }
        // A 2 px outline in or on the item, shown.
        function ringOf(f) {
            const d = [f]
            for (let i = 0; i < d.length && i < 40; i++) for (const k of d[i].children || []) d.push(k)
            return d.find(x => x && x.border !== undefined && x.border.width >= 2 && x.visible && x.color !== undefined && x.color.a === 0) || null
        }

        // Everything under `o`, the popups' contents too (a menu, a dialog).
        function everything(o) {
            const out = [], seen = []
            const walk = x => {
                if (!x || seen.indexOf(x) >= 0) return
                seen.push(x); out.push(x)
                const d = x.data || []
                for (let i = 0; i < d.length; i++) walk(d[i])
                if (x.contentItem && x.contentItem !== x) walk(x.contentItem)
            }
            walk(o)
            return out
        }
        // The form's own menus (MenuPopup: a tabOut; not a submenu), not
        // those of another file's component in it (a dialog's, a Loop
        // card's, Outlook's pane's): one whose parents reach the form
        // through no other file's type ("…_QMLTYPE_…"; the form's inline
        // components show by their bare names).
        function menus() {
            const own = m => {
                for (let p = m.parent; p; p = p.parent) {
                    if (p === form) return true
                    if (String(p).indexOf("_QMLTYPE_") >= 0) return false
                }
                return false
            }
            return everything(form).filter(x => x.tabOut !== undefined && x.items !== undefined && x.ownerMenu !== undefined && !x.ownerMenu && own(x))
        }
        function startsWith(prefix, inside) { return everything(inside || form).find(x => x.visible && x.Accessible && String(x.Accessible.name).indexOf(prefix) === 0 && x.width > 0) || null }

        // #1 (Codex on #1043): another tab open, the keyboard stays on the
        // chain (the header, the tabs, the bar) and gets back to Details,
        // then to the title; for every tab the header offers.
        function test_another_tab_keeps_the_keyboard_on_the_chain() {
            const others = form.tabNames.filter(t => t[0] !== "Details" && t[0] !== "Chat")
            verify(others.length >= 1, "a new meeting's other tab: " + JSON.stringify(form.tabNames))
            for (const t of others) {
                title()
                for (let i = 0; i < 80 && named() !== "Details"; i++) keyClick(Qt.Key_Tab, Qt.ShiftModifier)
                compare(named(), "Details", "the Details tab on the chain")
                for (let i = 0; i < 10 && named() !== t[1]; i++) keyClick(Qt.Key_Tab)
                compare(named(), t[1], "its tab")
                keyClick(Qt.Key_Return)
                tryCompare(form, "tab", t[0])
                for (const mods of [Qt.NoModifier, Qt.ShiftModifier]) {
                    const seen = []
                    for (let i = 0; i < 40; i++) {
                        keyClick(Qt.Key_Tab, mods)
                        verify(!!focused() && within(focused(), form), t[0] + ": the focus stays in the form after " + seen.join(" > "))
                        seen.push(named())
                        if (named() === "Details") break
                    }
                    compare(named(), "Details", t[0] + (mods ? ", Shift+Tab" : ", Tab") + " round to Details: " + seen.join(" > "))
                }
                keyClick(Qt.Key_Return)
                tryCompare(form, "tab", "Details")
                const seen = []
                for (let i = 0; i < 80 && named() !== "Add title"; i++) { keyClick(Qt.Key_Tab); seen.push(named()) }
                compare(named(), "Add title", "back on Details, Tab reaches the title: " + seen.join(" > "))
            }
        }

        // #1, #4 (Codex on #1043): Tab and Shift+Tab out of a menu go on
        // along the form's chain from its opener: every menu the form has
        // is wired, and each one an opener on the chain opens does it.
        function test_tab_out_of_every_menu_goes_on_along_the_chain() {
            const all = menus()
            // (18 on a new form: the rest are in its dialogs, or in rows not made.)
            verify(all.length >= 15, "the form's menus: " + all.length)
            compare(all.filter(m => typeof m.tabOut !== "function").map(m => { const o = []; for (let p = m.parent; p && o.length < 6; p = p.parent) o.push(String(p).split("(")[0]); return o.join(" < ") }), [], "every menu of the form goes on along the chain")
            // Recurrence's, as asked: Tab to Add channel, Shift+Tab to All day.
            const rec = byName("Recurrence")
            rec.forceActiveFocus(); keyClick(Qt.Key_Space)
            tryVerify(() => all.some(m => m.opened), 2000, "Recurrence's menu open")
            keyClick(Qt.Key_Tab)
            tryVerify(() => !all.some(m => m.opened), 2000, "closed")
            compare(named(), "Add channel", "Tab out of Recurrence's menu")
            rec.forceActiveFocus(); keyClick(Qt.Key_Space)
            tryVerify(() => all.some(m => m.opened), 2000)
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            tryVerify(() => !all.some(m => m.opened), 2000)
            compare(named(), "All day", "Shift+Tab out of Recurrence's menu")
            // Every opener on the chain (a list, a chevron button): out of
            // its menu, Tab and Shift+Tab go where they go from the opener.
            // (The calendar picker shows with two calendars to pick from.)
            form.targetCalendars = [{ id: "c1", name: "Calendar", color: "#5b5fc7" }, { id: "c2", name: "Team plans", color: "#c239b3" }]
            form.paneOpen = true
            waitForRendering(form)
            title()
            const stops = []
            // (Shift+Tab round: Tab in the body types a tab.)
            for (let i = 0; i < 100; i++) { keyClick(Qt.Key_Tab, Qt.ShiftModifier); if (named() === "Add title") break; stops.push(focused()) }
            const tried = []
            for (const s of stops) {
                // (A list, a chevron button, or one a menu sits in.)
                if (!(s.chevron === true || (s.Accessible && s.Accessible.role === Accessible.ComboBox) || all.some(m => within(m.parent, s)))) continue
                for (const mods of [Qt.NoModifier, Qt.ShiftModifier]) {
                    s.forceActiveFocus(); keyClick(Qt.Key_Tab, mods)
                    const want = focused()
                    s.forceActiveFocus(); keyClick(Qt.Key_Space)
                    const m = all.find(x => x.opened)
                    // (Not a menu: the date fields' picker.)
                    if (!m) { keyClick(Qt.Key_Escape); break }
                    keyClick(Qt.Key_Tab, mods)
                    tryVerify(() => !m.opened, 2000, named(s) + "'s menu closed")
                    verify(focused() === want, named(s) + (mods ? ": Shift+Tab" : ": Tab") + " out of its menu to " + named(want) + ", got " + named())
                    tried.push(named(s))
                }
            }
            form.paneOpen = false
            form.targetCalendars = []
            for (const n of ["Recurrence", "Rich style", "Show as: Busy", "Categories", "Not private"])
                verify(tried.indexOf(n) >= 0, n + "'s menu tried: " + tried.join(", "))
            verify(tried.some(n => n.indexOf("Reminder") === 0) && tried.some(n => n.indexOf("Calendar") === 0), "the reminder's and the calendar picker's: " + tried.join(", "))
        }

        // #2 (Codex on #1043): a chip removed by key gives the focus to its
        // field, and typing goes on there; by mouse nothing moves.
        function test_a_chip_removed_by_key_gives_the_focus_to_its_field() {
            form.openNew(new Date(2026, 11, 31, 10, 0), [{ address: "a@example.com", name: "Ann" }, { address: "b@example.com", name: "Ben" }], null)
            waitForRendering(form)
            const ann = startsWith("Remove Ann")
            verify(ann, "Ann's remove")
            ann.forceActiveFocus()
            keyClick(Qt.Key_Space)
            tryCompare(form, "required", [{ address: "b@example.com", name: "Ben" }].map((p, i) => form.required[i]))
            compare(form.required.length, 1, "Ann gone")
            compare(named(), "Add required attendees", "the focus on the people field")
            keyClick(Qt.Key_C); keyClick(Qt.Key_O)
            compare(byName("Add required attendees").text, "co", "typing goes on in it")
            // Optional's.
            form.showOptional = true
            form.optional = [{ address: "c@example.com", name: "Cy" }]
            waitForRendering(form)
            startsWith("Remove Cy").forceActiveFocus()
            keyClick(Qt.Key_Return)
            compare(form.optional.length, 0, "Cy gone")
            compare(named(), "Add optional attendees", "the focus on the optional field")
            // By mouse: nothing moves.
            const ben = startsWith("Remove Ben")
            byName("Add title").forceActiveFocus()
            mouseClick(ben)
            compare(form.required.length, 0, "Ben gone")
            compare(named(), "Add title", "a click leaves the focus where it was")
            // The forward dialog's chips: the same.
            form.openForwardForTest()
            try {
                form.addForwardForTest("d@example.com", "Di")
                tryVerify(() => !!startsWith("Remove Di", form), 2000, "Di's chip")
                startsWith("Remove Di", form).forceActiveFocus()
                keyClick(Qt.Key_Space)
                compare(form.forwardForTest.people.length, 0, "Di gone")
                // (The dialog's field: a text field in the dialog, empty.)
                verify(!!focused() && String(focused()).indexOf("QQuickTextInput") === 0 && focused().text === "", "the focus on the forward field: " + String(focused()))
                keyClick(Qt.Key_E)
                compare(focused().text, "e", "typing goes on in it")
            } finally {
                keyClick(Qt.Key_Escape)
                tryVerify(() => !form.forwardForTest.open, 2000, "the forward dialog shut")
            }
        }

        // The top of `it`'s tree (a dialog's popup item, or the window's).
        function topOf(it) { let p = it; while (p && p.parent) p = p.parent; return p }
        // An invitation on Teams' page (read only), with a place and a
        // meeting link.
        function openInvitation() {
            form.teamsPage = true
            form.openEvent({ id: "E1", subject: "Plan", start_utc: "2026-12-31T18:00:00Z", end_utc: "2026-12-31T18:30:00Z", is_organizer: false,
                             join_url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_X%40thread.v2/0", organizer: { name: "Ann", address: "a@example.com" } }, false)
            form.location = "Room 1"
            waitForRendering(form)
            verify(form.inviteLayout, "the invitation's layout")
        }
        // Tab (or Shift+Tab) round from `start` back to it: each stop's name.
        function round(start, mods) {
            start.forceActiveFocus()
            const seen = []
            for (let i = 0; i < 60; i++) {
                keyClick(Qt.Key_Tab, mods)
                if (focused() === start) break
                seen.push(named() || String(focused()))
            }
            return seen
        }

        // Codex on #1043, the coordinator's review: a menu in a modal
        // dialog keeps Tab in the dialog (its opener isn't in the form);
        // the title stays as it was.
        function test_a_dialogs_menu_keeps_tab_in_the_dialog() {
            title().text = "Plan"
            // The repeat dialog: its number field, the unit's menu.
            form.pickRepeat(1)
            let every = null
            tryVerify(() => { every = everything(form).find(x => x.visible && x.Accessible && x.Accessible.name === "Repeat every" && String(x).indexOf("QQuickTextInput") === 0); return !!every }, 2000, "the repeat dialog")
            const unitMenu = everything(form).find(x => x.tabOut !== undefined && x.items !== undefined && x.parent && x.parent.Accessible && x.parent.Accessible.name === "Repeat unit")
            verify(unitMenu, "the unit's menu")
            for (const mods of [Qt.NoModifier, Qt.ShiftModifier]) {
                every.forceActiveFocus()
                unitMenu.open()
                tryVerify(() => unitMenu.opened, 2000)
                keyClick(Qt.Key_Tab, mods)
                tryVerify(() => !unitMenu.opened, 2000)
                verify(!!focused() && topOf(focused()) === topOf(every), (mods ? "Shift+Tab" : "Tab") + ": the focus in the dialog, on " + named())
                keyClick(Qt.Key_X)
                compare(byName("Add title").text, "Plan", "the title as it was")
            }
            keyClick(Qt.Key_Escape)
            // The response note's dialog: its menu.
            openInvitation()
            form.openRsvpNoteForTest()
            let respMenu = null
            tryVerify(() => { respMenu = everything(form).find(x => x.tabOut !== undefined && x.items !== undefined && x.parent && x.parent.Accessible && x.parent.Accessible.name === "Response" && x.parent.visible); return !!respMenu }, 2000, "the response dialog")
            const note = everything(topOf(respMenu.parent)).find(x => x.visible && (String(x).indexOf("QQuickTextEdit") === 0 || String(x).indexOf("QQuickTextInput") === 0 || String(x).indexOf("QQuickTextArea") === 0))
            verify(note, "the dialog's note")
            const subject = form.event.subject
            for (const mods of [Qt.NoModifier, Qt.ShiftModifier]) {
                note.forceActiveFocus()
                respMenu.open()
                tryVerify(() => respMenu.opened, 2000)
                keyClick(Qt.Key_Tab, mods)
                tryVerify(() => !respMenu.opened, 2000)
                verify(!!focused() && topOf(focused()) === topOf(note), (mods ? "Shift+Tab" : "Tab") + ": the focus in the dialog, on " + named())
                keyClick(Qt.Key_Y)
                compare(byName("Plan") ? "Plan" : form.event.subject, subject, "nothing of the meeting typed over")
            }
            form.closeRsvpNoteForTest()
        }

        // The coordinator's review: with the fields hidden (an invitation)
        // Tab reaches the page's own stops Qt's Tab took (Show meeting
        // info) and comes back to the tabs, both ways.
        function test_an_invitations_own_stops_are_on_the_chain() {
            openInvitation()
            const details = byName("Details")
            verify(details, "the Details tab")
            const on = round(details, Qt.NoModifier), back = round(details, Qt.ShiftModifier)
            console.log("invitation, Tab: " + on.join(" > "))
            console.log("invitation, Shift+Tab: " + back.join(" < "))
            // (Show or Hide meeting info: the info shows at first.)
            const info = on.find(n => /^(Show|Hide) meeting info$/.test(n))
            verify(!!info, "Tab reaches Show/Hide meeting info: " + on.join(" > "))
            verify(back.indexOf(info) >= 0, "Shift+Tab too: " + back.join(" < "))
            compare(on.filter(n => n !== "Details"), back.filter(n => n !== "Details").reverse(), "the same stops both ways")
            // On from inside the page: Tab after Show meeting info is the
            // page's next stop or the bar, not the tabs.
            byName(info).forceActiveFocus()
            keyClick(Qt.Key_Tab)
            compare(named(), on[on.indexOf(info) + 1], "on from its place")
        }

        // The coordinator's review: a meeting page with stops of its own
        // that only Qt's Tab reaches (as Shared's list): both on the chain.
        function test_a_meeting_pages_own_stops_are_on_the_chain() {
            openInvitation()
            const page = everything(form).find(x => x.parent === form && x.z === 10 && String(x).indexOf("QQuickRectangle") === 0)
            verify(page, "the meeting pages' frame")
            form.tab = "Attendance"
            tryVerify(() => page.visible, 2000, "a meeting page open")
            const standIn = Qt.createQmlObject('import QtQuick; Item { anchors.fill: parent; '
                + 'Rectangle { y: 40; width: 80; height: 24; activeFocusOnTab: true; Accessible.role: Accessible.Button; Accessible.name: "Stand-in one" } '
                + 'Rectangle { y: 80; width: 80; height: 24; activeFocusOnTab: true; Accessible.role: Accessible.Button; Accessible.name: "Stand-in two" } }', page)
            try {
                waitForRendering(form)
                // (An invitation offers no Attendance tab: round from Details'.)
                const tab = byName("Details")
                verify(tab, "the Details tab")
                const on = round(tab, Qt.NoModifier), back = round(tab, Qt.ShiftModifier)
                console.log("meeting page, Tab: " + on.join(" > "))
                console.log("meeting page, Shift+Tab: " + back.join(" < "))
                verify(on.indexOf("Stand-in one") >= 0 && on.indexOf("Stand-in two") > on.indexOf("Stand-in one"), "Tab reaches both: " + on.join(" > "))
                verify(back.indexOf("Stand-in two") >= 0 && back.indexOf("Stand-in one") > back.indexOf("Stand-in two"), "Shift+Tab too: " + back.join(" < "))
                compare(on, back.slice().reverse(), "the same stops both ways")
                compare(on[on.indexOf("Stand-in two") + 1], "RSVP", "after the page: the bar")
                // From inside the page, on an item that isn't a stop: on
                // from its place (the page's first stop), back to the one
                // before it (the last before the page), not the tabs' start.
                standIn.forceActiveFocus()
                keyClick(Qt.Key_Tab)
                compare(named(), "Stand-in one", "Tab from the page's own item")
                standIn.forceActiveFocus()
                keyClick(Qt.Key_Tab, Qt.ShiftModifier)
                compare(named(), on[on.indexOf("Stand-in one") - 1], "Shift+Tab from it")
            } finally {
                standIn.destroy()
                form.tab = "Details"
            }
        }

        // #2: a button turned off while it has the focus takes no more keys
        // (BarButton's and FmtButton's, as FormButton's). A held key's
        // repeats: key_press.test.mjs (QtTest sends no repeats).
        SignalSpy { id: spy; signalName: "clicked" }
        function test_a_button_turned_off_while_focused_takes_no_more_keys() {
            const body = byName("Type details for this new meeting")
            body.forceActiveFocus()
            keyClick(Qt.Key_A)
            const undo = byName("Undo typing")
            verify(undo && undo.enabledState, "Undo on after typing")
            spy.clear(); spy.target = undo
            undo.forceActiveFocus()
            keyClick(Qt.Key_Return)
            compare(spy.count, 1, "Enter undoes")
            tryVerify(() => !undo.enabledState, 2000, "nothing more to undo: Undo off, still focused")
            verify(undo.activeFocus, "the focus stays on it")
            keyClick(Qt.Key_Return); keyClick(Qt.Key_Enter); keyClick(Qt.Key_Space)
            compare(spy.count, 1, "Undo turned off takes no Enter or Space")
            // The command bar's (BarButton).
            const opts = byName("Meeting options")
            verify(opts && opts.enabledState === true, "Meeting options on")
            form.paneOpen = false
            spy.clear(); spy.target = opts
            try {
                opts.forceActiveFocus()
                opts.enabledState = false
                keyClick(Qt.Key_Return); keyClick(Qt.Key_Space)
                compare(spy.count, 0, "a bar button turned off takes no Enter or Space")
                verify(!form.paneOpen, "the pane stays shut")
                opts.enabledState = true
                keyClick(Qt.Key_Return)
                compare(spy.count, 1, "on again, Enter works it")
            } finally {
                opts.enabledState = true
                spy.target = null
                form.paneOpen = false
            }
        }

        // #2: Space and Enter work them.
        function test_space_and_enter_work_switches_buttons_and_lists() {
            const allDay = byName("All day")
            const was = form.allDay
            allDay.forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(form.allDay, !was, "Space toggles All day")
            keyClick(Qt.Key_Return)
            compare(form.allDay, was, "Enter toggles it back")
            const online = form.online
            byName("Online meeting").forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(form.online, !online, "Space toggles Online meeting")
            byName("+ Optional").forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => named() === "Add optional attendees", 2000, "Enter on + Optional: the optional field, focused")
            byName("Recurrence").forceActiveFocus()
            keyClick(Qt.Key_Space)
            tryVerify(() => !!focused() && String(focused().Accessible.role) === String(Accessible.MenuItem) || named() === "Does not repeat", 2000, "Space opens the repeat list: " + named())
            keyClick(Qt.Key_Escape)
            tryCompare(root.Window, "activeFocusItem", byName("Recurrence"), 2000, "Esc: back on Recurrence")
        }

        // #3: in the body Tab and Ctrl+Tab type a tab and keep the focus,
        // Shift+Tab goes back to the Online meeting switch, F6 and
        // Shift+F6 are the window's.
        function test_the_body_keeps_tab_and_gives_back_shift_tab() {
            const body = byName("Type details for this new meeting")
            body.forceActiveFocus()
            keyClick(Qt.Key_Tab)
            compare(focused(), body, "Tab stays in the body")
            compare(body.getText(0, body.length).split("\t").length - 1, 1, "a tab typed")
            keyClick(Qt.Key_Tab, Qt.ControlModifier)
            compare(focused(), body, "Ctrl+Tab too")
            compare(body.getText(0, body.length).split("\t").length - 1, 2, "two tabs typed")
            keyClick(Qt.Key_F6)
            keyClick(Qt.Key_F6, Qt.ShiftModifier)
            compare(root.f6, 2, "F6 and Shift+F6 are the window's")
            body.forceActiveFocus()
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            compare(named(), "Online meeting", "Shift+Tab: the Online meeting switch")
        }

        // #4: a picker or list opened from the chain closes on Esc, the
        // form stays open and the focus is back on its opener.
        function test_esc_closes_a_list_not_the_form() {
            const start = byName("Start date")
            start.forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => !within(focused(), start) && !!focused(), 2000, "the date picker has the focus")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === start, 2000, "Esc: back on Start date, " + named())
            verify(view.formOpen && form.visible, "the form stays")

            const time = byName("Start time")
            time.forceActiveFocus()
            keyClick(Qt.Key_Down, Qt.AltModifier)
            tryVerify(() => focused() !== time && !!focused(), 2000, "the time list has the focus")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === time, 2000, "Esc: back on Start time, " + named())
            verify(view.formOpen && form.visible, "the form stays")

            const show = byName("Show as: Busy")
            show.forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() !== show && !!focused(), 2000, "the Show as menu has the focus")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === show, 2000, "Esc: back on Show as")
            verify(view.formOpen && form.visible, "the form stays")

            // (Esc on the form itself still asks to close it.)
            byName("Add title").forceActiveFocus()
            keyClick(Qt.Key_Escape)
            tryVerify(() => !view.formOpen || !form.visible, 2000, "Esc on the form closes it")
        }

        // A date picked with the keyboard alone: Enter opens the picker on
        // the field's day, the arrows move a day or a week, Enter picks it
        // and the focus is back on the field.
        function test_a_date_picked_by_keyboard() {
            const start = byName("Start date")
            start.forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => !within(focused(), start) && !!focused(), 2000, "the picker has the focus")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() === start, 2000, "back on Start date")
            compare([form.startAt.getFullYear(), form.startAt.getMonth() + 1, form.startAt.getDate(), form.startAt.getHours()], [2027, 1, 8, 10], "Dec 31 + 1 day + 1 week, at 10")
        }

        // Codex on #1043: the picker opened by keyboard, then moved by
        // mouse (Next month, a month picked, Go to today): the keyboard's
        // day follows the month shown, the same day number else the
        // month's last day; Go to today is today.
        function test_the_keyboards_day_follows_the_month_shown() {
            const start = byName("Start date")
            const inPicker = n => everything(form).find(x => x.visible && x.Accessible && x.Accessible.name === n && x.width > 0)
            const pickedBy = (move, keys) => {
                start.forceActiveFocus()
                keyClick(Qt.Key_Return)
                tryVerify(() => !within(focused(), start) && !!focused(), 2000, "the picker has the focus")
                move()
                for (const k of keys || []) keyClick(k)
                keyClick(Qt.Key_Return)
                tryVerify(() => focused() === start, 2000, "back on Start date")
                return [form.startAt.getFullYear(), form.startAt.getMonth() + 1, form.startAt.getDate()]
            }
            // Dec 31: Next month by mouse, Enter: Jan 31.
            compare(pickedBy(() => mouseClick(inPicker("Go to next month"))), [2027, 1, 31], "Next month: the same day")
            // Jan 31: Next month, Enter: Feb 28 (the month's last day).
            compare(pickedBy(() => mouseClick(inPicker("Go to next month"))), [2027, 2, 28], "into February: its last day")
            // Feb 28: April picked from the months beside, then Right.
            compare(pickedBy(() => mouseClick(inPicker(Qt.locale().standaloneMonthName(3, Locale.LongFormat))), [Qt.Key_Right]),
                    [2027, 4, 29], "April picked: the 28th there, then a day on")
            // Go to today by mouse, Enter: today.
            const t = new Date()
            compare(pickedBy(() => mouseClick(inPicker("Go to today"))), [t.getFullYear(), t.getMonth() + 1, t.getDate()], "Go to today: today")
        }

        // Codex on #1043: an added tab's keys do what its click does. The
        // open one's Return opens its chevron menu (Rename, Remove, Move,
        // Settings), Esc and a pick give the focus back to the tab; one that
        // isn't open opens. The Menu key and Shift+F10 open the right
        // click's menu.
        function test_an_added_tabs_keys_do_what_its_click_does() {
            openInvitation()
            const entry = (key, label) => ({ key: key, label: label })
            form.addedTabs = [{ id: "t1", name: "Notes", content_template: "", menu: [entry("reloadTab", "Reload tab"), entry("renameTab", "Rename")], context_menu: [entry("renameTab", "Rename")] },
                              { id: "t2", name: "Board", content_template: "", menu: [], context_menu: [entry("aboutTab", "About this tab"), entry("renameTab", "Rename")] }]
            form.openTabForTest("t1")
            waitForRendering(form)
            const tabNamed = n => everything(form).find(x => x.visible && x.Accessible && x.Accessible.role === Accessible.PageTab && x.Accessible.name === n && x.width > 0)
            const open = () => menus().find(m => m.opened) || null
            const labels = m => m.items.map(i => i.label)
            const notes = tabNamed("Notes"), board = tabNamed("Board")
            verify(!!notes && !!board, "both added tabs in the row")
            notes.forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => !!open(), 2000, "Return on the open tab opens its menu")
            compare(labels(open()), ["Reload tab", "Rename"], "its chevron menu")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !open(), 2000, "Esc closes it")
            tryVerify(() => focused() === notes, 2000, "the focus back on the tab after Esc")
            keyClick(Qt.Key_Space)
            tryVerify(() => !!open(), 2000, "Space too")
            keyClick(Qt.Key_Return)
            tryVerify(() => !open(), 2000, "Reload tab picked")
            tryVerify(() => focused() === notes, 2000, "the focus back on the tab after a pick")
            const dialog = form.meetingTabDialogForTest()
            try {
                keyClick(Qt.Key_Return)
                tryVerify(() => !!open(), 2000, "the menu again")
                keyClick(Qt.Key_Down)
                keyClick(Qt.Key_Return)
                tryVerify(() => dialog.opened, 2000, "Down, Return: Rename runs")
            } finally { if (dialog.opened) dialog.close() }
            tryVerify(() => !dialog.opened, 2000, "the dialog closed")
            compare(form.tab, "t1", "Notes still open")
            // Shift+F10 and the Menu key: the open tab's chevron menu.
            notes.forceActiveFocus()
            keyClick(Qt.Key_F10, Qt.ShiftModifier)
            tryVerify(() => !!open(), 2000, "Shift+F10 on the open tab")
            compare(labels(open()), ["Reload tab", "Rename"], "its chevron menu")
            compare([Math.round(open().x), Math.round(open().y)], [0, Math.round(notes.height)], "at the tab's lower left corner")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === notes, 2000, "back on the tab")
            // A tab that isn't open: Return opens it, no menu.
            board.forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => form.tab === "t2", 2000, "Return opens Board")
            verify(!open(), "no menu")
            // Board is open now, with no chevron (its menu is empty): the
            // Menu key opens its right click's menu.
            const board2 = tabNamed("Board")
            board2.forceActiveFocus()
            keyClick(Qt.Key_Menu)
            tryVerify(() => !!open(), 2000, "the Menu key")
            compare(labels(open()), ["About this tab", "Rename"], "the right click's menu")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === board2, 2000, "back on Board")
        }

        // The month moved by mouse to one whose same day can't be picked (End
        // date: back into the start's month, on a day before the start): the
        // keyboard's day is the nearest that can (TASK-1162; it was one that
        // couldn't, where Enter picked nothing). No step leaves the range.
        function test_a_month_moved_by_mouse_keeps_the_day_in_the_range() {
            form.openNew(new Date(2026, 11, 15, 10, 0), [], null)
            form.setEnd(new Date(2027, 0, 10, 10, 30))
            compare([form.endAt.getMonth() + 1, form.endAt.getDate()], [1, 10], "the end on Jan 10")
            const end = byName("End date")
            const inPicker = n => everything(form).find(x => x.visible && x.Accessible && x.Accessible.name === n && x.width > 0)
            const on = (n, why) => tryVerify(() => !!focused() && focused().Accessible.name === n, 2000, why)
            end.forceActiveFocus()
            keyClick(Qt.Key_Return)
            on("10, January, 2027", "the picker has the focus, on the end")
            mouseClick(inPicker("Go to previous month"))
            on("15, December, 2026", "not Dec 10, before the start: the start's day")
            compare([form.endAt.getMonth() + 1, form.endAt.getDate()], [1, 10], "the end unchanged")
            // Right and Down move it on, Enter picks.
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Down)
            on("23, December, 2026", "a day and a week on")
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() === end, 2000, "back on End date")
            compare([form.endAt.getFullYear(), form.endAt.getMonth() + 1, form.endAt.getDate()], [2026, 12, 23], "Dec 15 + 1 day + 1 week")
            // A step out of the range is refused, whichever key.
            keyClick(Qt.Key_Return)
            on("23, December, 2026", "the picker again")
            keyClick(Qt.Key_Up)
            on("16, December, 2026", "Up, a week back")
            keyClick(Qt.Key_Up)
            on("16, December, 2026", "Up again (Dec 9) refused")
            keyClick(Qt.Key_Left)
            on("15, December, 2026", "Left, to the start's day")
            keyClick(Qt.Key_Left)
            on("15, December, 2026", "Left again (Dec 14) refused")
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() === end, 2000, "back on End date")
            compare([form.endAt.getMonth() + 1, form.endAt.getDate()], [12, 15], "the start's day picked")
        }

        // A time picked from its list with the keyboard alone.
        function test_a_time_picked_by_keyboard() {
            const time = byName("Start time")
            time.forceActiveFocus()
            keyClick(Qt.Key_Down, Qt.AltModifier)
            tryVerify(() => focused() !== time, 2000)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() === time, 2000, "back on Start time")
            compare(form.startAt.getHours() * 60 + form.startAt.getMinutes(), 10 * 60 + 30, "10:30, a step on")
        }
    }
}
