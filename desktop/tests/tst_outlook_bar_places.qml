// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The command bar of your own meeting's page, item by item where Teams 26334
// has them (TASK-1021, TASK-1051), and the greys of what can't be changed
// there (TASK-0830), measured 2026-12-31 at 100 %. In OST's own font, whose
// widths are Segoe UI's. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1500
    height: 800

    FontLoader { id: regular; source: "../assets/fonts/OSTSans-Regular.ttf" }
    FontLoader { id: semibold; source: "../assets/fonts/OSTSans-Semibold.ttf" }
    Ost.Theme { id: theme }
    AppHostBackend { id: appHostBackend }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    TestCase {
        name: "OutlookBarPlaces"
        when: windowShown

        function find(item, test, out) {
            if (!item || item.visible === false) return out
            if (test(item)) out.push(item)
            for (let i = 0; i < item.children.length; i++) find(item.children[i], test, out)
            return out
        }
        property Item form: null
        function initTestCase() {
            tryCompare(regular, "status", FontLoader.Ready)
            tryCompare(semibold, "status", FontLoader.Ready)
            compare(theme.font, regular.name)
            form = view.needForm()
            view.formOpen = true
            form.openEvent({ id: "AAMkBar=", subject: "Plan", event_type: "singleInstance", is_organizer: true, show_as: "busy",
                             join_url: "https://teams.example/meet/1", start_utc: "2027-01-12T22:00:00Z", end_utc: "2027-01-12T22:30:00Z" }, true)
            verify(form.outlookEdit, "Outlook's page")
            waitForRendering(form)
        }
        function cleanup() { theme.dark = theme.highContrast = false }

        function button(name) {
            const b = find(form, it => it.enabledState !== undefined && it.chevron !== undefined && it.pad !== undefined && it.Accessible.name.split(",")[0] === name, [])
            compare(b.length, 1, name)
            return b[0]
        }

        function test_every_item_is_where_teams_has_it() {
            const at = it => it.mapToItem(form, 0, 0).x
            // (By their places from Event, and from Share: between them Teams
            // has Delete for a meeting nobody is invited to, OST Cancel.)
            const teams = [["Event", 0, 73.78], ["Series", 77.78, 76.28]]
            const after = [["Share", 0, 48], ["Duplicate event", 52, 32], ["Busy", 97, 82.67], ["Reminder", 183.67, 48], ["Categories", 235.67, 48],
                ["Not private", 287.67, 48], ["Apps", 348.67, 32], ["Print", 393.67, 32]]
            for (const row of [teams, after])
                for (const [name, x, w] of row) {
                    const b = button(name)
                    fuzzyCompare(at(b) - at(button(row[0][0])), x, 0.3, name + "'s place")
                    fuzzyCompare(b.width, w, 0.2, name + "'s width")
                    compare(b.height, 32)
                }
            for (const [name, w] of [["Join", 77.75], ["Chat with participants", 81.22]]) fuzzyCompare(button(name).width, w, 0.2, name + "'s width")
        }

        function test_duplicate_has_teams_glyph() { compare(button("Duplicate event").icon, "copy-20") }

        // The Teams switch of a meeting that is one already, and its label.
        function test_what_cant_be_changed_is_grey_in_every_theme_data() {
            return [{ tag: "light", ink: "#bdbdbd", track: "#f0f0f0" }, { tag: "dark", dark: true, ink: "#5c5c5c", track: "#141414" },
                { tag: "High contrast", dark: true, hc: true, ink: "#5c5c5c", track: "#141414" }]
        }
        function test_what_cant_be_changed_is_grey_in_every_theme(d) {
            theme.dark = !!d.dark
            theme.highContrast = !!d.hc
            const sw = find(form, it => it.on !== undefined && it.enabledState === false && it.accessible === "Microsoft Teams meeting", [])[0]
            verify(sw, "the switch, off limits")
            compare(sw.on, true)
            compare(String(sw.color), d.track, "its track")
            compare(String(find(sw, it => it.radius === 7, [])[0].color), d.ink, "its knob")
            compare(String(find(form, it => it.text === "Microsoft Teams meeting" && it.font !== undefined, [])[0].color), d.ink, "its label")
            const print = button("Print")
            print.enabledState = false
            compare(String(print.plainColor), d.ink, "a bar button turned off")
            print.enabledState = true
        }
    }
}
