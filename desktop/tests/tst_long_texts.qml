// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A translation is often half as long again as the English text (TASK-1396):
// Report a concern's reasons and its last line, Plans and upgrades' benefits
// and the shortcuts' Apply button wrap or grow with it, what stands below
// moves down, and in English everything keeps the places measured in Teams
// (in the app's own font: a system's may be so wide that English wraps).
Item {
    id: top
    width: 1100; height: 1000

    FontLoader { id: regular; source: "../assets/fonts/OSTSans-Regular.ttf" }
    FontLoader { id: semibold; source: "../assets/fonts/OSTSans-Semibold.ttf" }
    Ost.Theme { id: theme }
    Backend { id: backend }
    CallBackend { id: callBackend }
    QtObject { id: window; property string shortcutProfile: "default"; property var appTheme: theme }
    Component.onCompleted: { Backends.core = backend; Backends.call = callBackend }

    Component { id: reportMade; Ost.ReportUserDialog { } }
    Component { id: plansMade; Ost.PlansPage { width: 962 } }
    Component { id: shortcutsMade; Ost.KeyboardShortcuts { } }

    TestCase {
        name: "LongTexts"
        when: windowShown

        function initTestCase() { compare(regular.status, FontLoader.Ready); compare(semibold.status, FontLoader.Ready) }
        function init() { failOnWarning(/TypeError|ReferenceError|Unable to assign|Cannot read|binding loop|Binding loop/) }
        function cleanup() { top.height = 1000; tryCompare(top.Window.window, "height", 1000) }

        function all(item, pred, out) {
            out = out || []
            if (!item || !item.visible) return out
            if (pred(item)) out.push(item)
            for (const c of item.children) all(c, pred, out)
            return out
        }
        function isText(i) { return typeof i.text === "string" && i.paintedWidth !== undefined && i.text !== "" }
        function named(root, role, name) { return all(root, i => i.Accessible.role === role && i.Accessible.name === name)[0] }
        /// Where `i` lies in `root`: a text by what it paints, anything else by its box.
        function box(i, root) {
            const p = i.mapToItem(root, 0, 0)
            return { left: p.x, top: p.y, right: p.x + (isText(i) ? Math.max(i.paintedWidth, i.width) : i.width), bottom: p.y + i.height }
        }
        function longer(texts) { for (const t of texts) t.text = t.text + " " + t.text; settled() }
        /// (A column places its rows with the next frame.)
        function settled() { waitForPolish(top.Window.window); waitForPolish(top.Window.window) }

        // ---- Report a concern ----
        function report() {
            const d = createTemporaryObject(reportMade, top)
            d.show("8:orgid:someone"); tryCompare(d, "opened", true); settled()
            const c = d.contentItem, note = all(c, i => isText(i) && i.text.indexOf("LinkId=521839") > 0)[0]
            return { d: d, c: c, note: note, radios: all(c, i => i.Accessible.role === Accessible.RadioButton),
                     details: all(c, i => i.Accessible.role === Accessible.EditableText)[0].parent.parent.parent,
                     cancel: named(c, Accessible.Button, "Cancel"), send: named(c, Accessible.Button, "Send") }
        }
        function test_report_in_english_is_as_measured() {
            const r = report()
            compare(r.d.height, 763)
            compare(r.radios.length, 11)
            r.radios.forEach((x, i) => { compare(box(x, r.c).top, 100 + 42 * i); compare(x.height, 32) })
            const b = box(r.details, r.c)
            compare(b.top, 568); compare(b.bottom, 662)
            compare(box(r.note, r.c).top, 678)
            compare(box(r.cancel, r.c).top, 706); compare(box(r.send, r.c).top, 706)
        }
        function test_report_with_longer_reasons() {
            const r = report()
            longer([r.radios[4], r.radios[1]].map(x => all(x, isText)[0]))
            let below = 0
            for (const x of r.radios) {
                const b = box(x, r.c), t = box(all(x, isText)[0], r.c)
                verify(t.right <= 575.5, "a reason ends at " + t.right + " of 575")
                verify(t.bottom <= b.bottom && t.top >= b.top, "a reason is taller than its row")
                verify(b.top >= below, "a reason lies over the one above")
                below = b.bottom
            }
            verify(box(r.details, r.c).top >= below, "the details box lies over the reasons")
            // (The dialog grows with them, so nothing has to scroll here.)
            const more = r.radios.reduce((s, x) => s + x.height - 32, 0)
            compare(r.d.height, 763 + more)
            compare(box(r.cancel, r.c).top, 706 + more)
        }
        function test_report_with_a_longer_last_line() {
            const r = report()
            r.note.text = "Please do not provide any personal or sensitive information here. " + r.note.text
            settled()
            verify(r.note.lineCount > 1)
            verify(box(r.note, r.c).bottom <= box(r.cancel, r.c).top, "the last line stands beside the buttons")
            verify(box(r.details, r.c).bottom <= box(r.note, r.c).top, "the last line lies over the details")
        }
        /// The line that says the report didn't go: whole above the last line, however long.
        function test_report_that_did_not_go_data() { return [{ tag: "one line", times: 1, lines: 1 }, { tag: "wrapped", times: 5, lines: 2 }] }
        function test_report_that_did_not_go(d) {
            const r = report()
            r.d.error = Array(d.times).fill("Report didn't send. Try again.").join(" "); settled()
            const line = all(r.c, i => i.text === r.d.error)[0], b = box(line, r.c)
            compare(line.lineCount, d.lines)
            verify(b.right <= 575.5, "the line ends at " + b.right + " of 575")
            verify(b.top >= box(r.details, r.c).bottom, "the line lies over the details")
            verify(b.top + Math.max(line.height, line.paintedHeight) <= box(r.note, r.c).top, "the line is cut at the bottom")
            r.d.error = ""; settled()
            compare(r.d.height, 763)
        }
        function test_report_in_a_short_window_keeps_its_buttons() {
            top.height = 500; tryCompare(top.Window.window, "height", 500)
            const r = report()
            longer(all(r.radios[4], isText).slice(0, 1))
            compare(r.d.height, 476)
            compare(box(r.cancel, r.c).bottom, 476 - 25)
        }

        // ---- Plans and upgrades ----
        function plans(width) {
            const p = createTemporaryObject(plansMade, top, { width: width })
            settled()
            const upgrade = named(p, Accessible.Button, "Upgrade"), verifyIt = named(p, Accessible.Button, "Verify subscription")
            const free = all(p, i => i.text === "Your free benefits")[0]
            // (A benefit: a text of 14 beside its mark.)
            const lines = all(p, i => isText(i) && i.parent.spacing === 5)
            return { p: p, plan: upgrade.parent, free: free.parent, upgrade: upgrade, verifyIt: verifyIt,
                     planLines: lines.filter(t => t.parent.modelData.icon !== undefined), freeLines: lines.filter(t => t.parent.modelData.icon === undefined) }
        }
        function test_plans_in_english_are_as_measured() {
            const v = plans(962)
            compare(v.planLines.length, 6); compare(v.freeLines.length, 3)
            v.planLines.forEach((t, i) => { compare(box(t, v.plan).top, 150 + 36 * i); compare(t.height, 20); compare(t.lineCount, 1) })
            v.freeLines.forEach((t, i) => { compare(box(t, v.free).top, 136 + 36 * i); compare(t.lineCount, 1) })
            compare(v.plan.height, 554); compare(v.free.height, 520)
            compare(v.upgrade.y, 408); compare(v.verifyIt.y, 492)
        }
        function test_plans_with_longer_benefits_data() { return [{ tag: "side by side", width: 962 }, { tag: "one under the other", width: 500 }] }
        function test_plans_with_longer_benefits(d) {
            const v = plans(d.width)
            longer(v.planLines.concat(v.freeLines))
            for (const [card, lines] of [[v.plan, v.planLines], [v.free, v.freeLines]]) {
                let below = 0
                for (const t of lines) {
                    const b = box(t, card)
                    verify(b.right <= card.width - 12, "a benefit ends at " + b.right + " of " + card.width)
                    verify(b.top >= below, "a benefit lies over the one above")
                    below = b.bottom
                }
                verify(below <= (card === v.plan ? v.upgrade.y - 12 : card.height - 12), "the benefits need more than their card has")
            }
            // What stands under them keeps its distances, and the cards theirs.
            compare(v.verifyIt.y - v.upgrade.y, 84)
            compare(v.plan.height - v.verifyIt.y, 62)
            compare(v.plan.height - v.free.height, 34)
            verify(v.p.height >= box(v.free, v.p).bottom && v.p.height >= box(v.plan, v.p).bottom, "the page ends above a card's end")
        }

        // ---- Keyboard shortcuts ----
        function test_apply_grows_with_its_word() {
            const ks = createTemporaryObject(shortcutsMade, top)
            ks.open(); tryCompare(ks, "opened", true)
            ks.chosen = ks.profiles[1]; settled()
            const c = ks.contentItem, apply = named(c, Accessible.Button, "Apply"), word = all(apply, isText)[0]
            const view = all(c, i => i.name === "options-20")[0].parent
            compare(apply.width, Math.max(62, word.implicitWidth + 24))
            fuzzyCompare(apply.width, 62, 4) // (in English as Teams', measured)
            word.text = "Apply these"
            verify(apply.width >= word.implicitWidth + 24, "the word is wider than its button")
            compare(view.x, apply.x + apply.width + 8)
        }
    }
}
